// Original notice from elpa-2018.05.001/elpa_transpose_vectors.F90:
// !    This file is part of ELPA.
// !
// !    The ELPA library was originally created by the ELPA consortium,
// !    consisting of the following organizations:
// !
// !    - Max Planck Computing and Data Facility (MPCDF), formerly known as
// !      Rechenzentrum Garching der Max-Planck-Gesellschaft (RZG),
// !    - Bergische Universität Wuppertal, Lehrstuhl für angewandte
// !      Informatik,
// !    - Technische Universität München, Lehrstuhl für Informatik mit
// !      Schwerpunkt Wissenschaftliches Rechnen ,
// !    - Fritz-Haber-Institut, Berlin, Abt. Theorie,
// !    - Max-Plack-Institut für Mathematik in den Naturwissenschaften,
// !      Leipzig, Abt. Komplexe Strukutren in Biologie und Kognition,
// !      and
// !    - IBM Deutschland GmbH
// !
// !
// !    More information can be found here:
// !    http://elpa.mpcdf.mpg.de/
// !
// !    ELPA is free software: you can redistribute it and/or modify
// !    it under the terms of the version 3 of the license of the
// !    GNU Lesser General Public License as published by the Free
// !    Software Foundation.
// !
// !    ELPA is distributed in the hope that it will be useful,
// !    but WITHOUT ANY WARRANTY; without even the implied warranty of
// !    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// !    GNU Lesser General Public License for more details.
// !
// !    You should have received a copy of the GNU Lesser General Public License
// !    along with ELPA.  If not, see <http://www.gnu.org/licenses/>
// !
// !    ELPA reflects a substantial effort on the part of the original
// !    ELPA consortium, and we ask you to respect the spirit of the
// !    license that we chose: i.e., please contribute any changes you
// !    may have back to the original ELPA library distribution, and keep
// !    any derivatives of ELPA under the same license that we chose for
// !    the original distribution, the GNU Lesser General Public License.
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
// ! Author: Andreas Marek, MPCDF
//! Bundled ELPA elpa_transpose_vectors.F90, real and complex double,
//! see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the original
//! COPYING. The elpa1_compute modules include it, once for each case.

macro_rules! Port_elpa_transpose_vectors {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            vmat_s: *const super::precision_kinds::$Port_kinds::Port_rck,
            ld_s: i32,
            comm_s: i32,
            vmat_t: *mut super::precision_kinds::$Port_kinds::Port_rck,
            ld_t: i32,
            comm_t: i32,
            nvs: i32,
            nvr: i32,
            nvc: i32,
            nblk: i32,
            nrThreads: i32,
        ) {
            use super::elpa_utilities::least_common_multiple;
            use super::precision_kinds::{Port_case, Port_vector_allocation, $Port_kinds::*};
            use crate::port_elpa::*;
            use crate::port_openmp::{parallel, port_barrier, port_for_static};
            let _ = (obj, nrThreads);
            let (mut myps, mut mypt, mut nps, mut npt, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(comm_s, &mut myps, &mut mpierr);
            mpi_comm_size(comm_s, &mut nps, &mut mpierr);
            mpi_comm_rank(comm_t, &mut mypt, &mut mpierr);
            mpi_comm_size(comm_t, &mut npt, &mut mpierr);
            let lcm_s_t = least_common_multiple(nps, npt);
            let nblks_tot = (nvr + nblk - 1) / nblk;
            let nblks_skip = ((nvs - 1) / (nblk * lcm_s_t)) * lcm_s_t;
            let mut aux = Port_allocate::<Port_rck>(
                &[(nblks_tot - nblks_skip + lcm_s_t - 1) / lcm_s_t, nblk, nvc],
                Port_vector_allocation!($Port_CASE, 120),
            );
            // Shared column storage; original work-sharing barriers surround master MPI.
            let Port_aux = aux.as_mut_ptr();
            let Port_mpierr = &raw mut mpierr;
            parallel(&|| {
                let aux = Port_aux;
                let mpierr = Port_mpierr;
                for n in 0..=lcm_s_t - 1 {
                    let ips = n % nps;
                    let ipt = n % npt;
                    if mypt == ipt {
                        let nblks_comm = (nblks_tot - nblks_skip - n + lcm_s_t - 1) / lcm_s_t;
                        let auxstride = nblk * nblks_comm;
                        if nblks_comm != 0 {
                            if myps == ips {
                                port_for_static(1, (nvc + 1).into(), 1, |Port_first, Port_last| {
                                    for lc in Port_first as i32..Port_last as i32 {
                                        let mut i = nblks_skip + n;
                                        while i <= nblks_tot - 1 {
                                            let k = (i - nblks_skip - n) / lcm_s_t * nblk
                                                + (lc - 1) * auxstride;
                                            let ns = (i / nps) * nblk;
                                            let nl = (nvr - i * nblk).min(nblk);
                                            for Port_r in 1..=nl {
                                                *aux.add((k + Port_r - 1) as usize) =
                                                    Port_f2!(vmat_s,ld_s;ns + Port_r,lc);
                                            }
                                            i += lcm_s_t;
                                        }
                                    }
                                });
                            }
                            port_barrier();
                            if omp_get_thread_num() == 0 {
                                *mpierr = MPI_Bcast(
                                    aux.cast(),
                                    nblks_comm * nblk * nvc,
                                    Port_case!($Port_CASE, { MPI_REAL_PRECISION }, { MPI_COMPLEX_PRECISION }),
                                    ips,
                                    MPI_Comm_f2c(comm_s),
                                );
                            }
                            port_barrier();
                            port_for_static(1, (nvc + 1).into(), 1, |Port_first, Port_last| {
                                for lc in Port_first as i32..Port_last as i32 {
                                    let mut i = nblks_skip + n;
                                    while i <= nblks_tot - 1 {
                                        let k =
                                            (i - nblks_skip - n) / lcm_s_t * nblk + (lc - 1) * auxstride;
                                        let ns = (i / npt) * nblk;
                                        let nl = (nvr - i * nblk).min(nblk);
                                        for Port_r in 1..=nl {
                                            Port_f2!(vmat_t,ld_t;ns + Port_r,lc) =
                                                *aux.add((k + Port_r - 1) as usize);
                                        }
                                        i += lcm_s_t;
                                    }
                                }
                            });
                        }
                    }
                }
            });
        }
    };
}
pub(crate) use Port_elpa_transpose_vectors;
