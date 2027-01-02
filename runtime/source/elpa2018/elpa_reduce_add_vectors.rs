// Original notice from elpa-2018.05.001/elpa_reduce_add_vectors.F90:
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
// ! Author: Andreas Marek, MPCDF
//! Bundled ELPA elpa_reduce_add_vectors.F90, real and complex double,
//! see the ELPA terms in NOTICE.md. Copyright: the original ELPA consortium; see the original
//! COPYING. The elpa1_compute modules include it, once for each case.

macro_rules! Port_elpa_reduce_add_vectors {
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
            nvr: i32,
            nvc: i32,
            nblk: i32,
            nrThreads: i32,
        ) {
            use super::elpa_utilities::least_common_multiple;
            use super::precision_kinds::{Port_case, Port_vector_allocation, $Port_kinds::*};
            use crate::port_elpa::*;
            use crate::port_openmp::{port_barrier, port_for_static, port_parallel_num_threads};
            let _ = obj;
            let (mut myps, mut mypt, mut nps, mut npt, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(comm_s, &mut myps, &mut mpierr);
            mpi_comm_size(comm_s, &mut nps, &mut mpierr);
            mpi_comm_rank(comm_t, &mut mypt, &mut mpierr);
            mpi_comm_size(comm_t, &mut npt, &mut mpierr);
            let lcm_s_t = least_common_multiple(nps, npt);
            let nblks_tot = (nvr + nblk - 1) / nblk;
            let Port_dims = [(nblks_tot + lcm_s_t - 1) / lcm_s_t, nblk, nvc];
            let mut aux1 = Port_allocate::<Port_rck>(&Port_dims, Port_vector_allocation!($Port_CASE, 110));
            let mut aux2 = Port_allocate::<Port_rck>(&Port_dims, Port_vector_allocation!($Port_CASE, 111));
            let Port_aux1 = aux1.as_mut_ptr();
            let Port_aux2 = aux2.as_mut_ptr();
            let Port_mpierr = &raw mut mpierr;
            let Port_worker = || {
                let aux1 = Port_aux1;
                let aux2 = Port_aux2;
                let mpierr = Port_mpierr;
                for n in 0..=lcm_s_t - 1 {
                    let ips = n % nps;
                    let ipt = n % npt;
                    let auxstride = nblk * ((nblks_tot - n + lcm_s_t - 1) / lcm_s_t);
                    if myps == ips {
                        // The two column sweeps visit the same global blocks. Only
                        // ownership and the direction of the transfer change.
                        let Port_blocks = |Port_add: bool| {
                            let Port_np = if Port_add { npt } else { nps };
                            let Port_columns = |Port_first: core::ffi::c_long, Port_last: core::ffi::c_long| {
                                for lc in Port_first as i32..Port_last as i32 {
                                    let mut i = n;
                                    while i <= nblks_tot - 1 {
                                        let k = (i - n) / lcm_s_t * nblk + (lc - 1) * auxstride;
                                        let ns = (i / Port_np) * nblk;
                                        let nl = (nvr - i * nblk).min(nblk);
                                        for Port_r in 1..=nl {
                                            let Port_at = (k + Port_r - 1) as usize;
                                            if Port_add {
                                                let Port_t = vmat_t.offset(Port_offset2(ld_t, ns + Port_r, lc));
                                                *Port_t = *Port_t + *aux2.add(Port_at);
                                            } else {
                                                *aux1.add(Port_at) = Port_f2!(vmat_s,ld_s;ns + Port_r,lc);
                                            }
                                        }
                                        i += lcm_s_t;
                                    }
                                }
                            };
                            if cfg!(noomp) {
                                Port_columns(1, (nvc + 1).into());
                            } else {
                                port_for_static(1, (nvc + 1).into(), 1, Port_columns);
                            }
                        };
                        Port_blocks(false);
                        let k = nvc * auxstride;
                        if !cfg!(noomp) {
                            port_barrier();
                        }
                        if cfg!(noomp) || omp_get_thread_num() == 0 {
                            if k > 0 {
                                *mpierr = MPI_Reduce(
                                    aux1.cast(),
                                    aux2.cast(),
                                    k,
                                    Port_case!($Port_CASE, { MPI_REAL_PRECISION }, { MPI_COMPLEX_PRECISION }),
                                    MPI_SUM,
                                    ipt,
                                    MPI_Comm_f2c(comm_t),
                                );
                            }
                        }
                        if !cfg!(noomp) {
                            port_barrier();
                        }
                        if mypt == ipt {
                            Port_blocks(true);
                        }
                    }
                }
            };
            if cfg!(noomp) {
                Port_worker();
            } else {
                port_parallel_num_threads(nrThreads as u32, &Port_worker);
            }
            drop((aux1, aux2));
        }
    };
}
pub(crate) use Port_elpa_reduce_add_vectors;
