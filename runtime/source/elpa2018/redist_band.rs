// Original notice from elpa-2018.05.001/redist_band.F90:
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
//! Bundled ELPA redist_band.F90, real and complex double branches, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! mod_redist_band_real.F90 and mod_redist_band_complex.F90 include it.
macro_rules! Port_redist_band {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident) => {
        #[allow(clippy::too_many_arguments, clippy::missing_safety_doc)]
        pub unsafe fn $Port_name(
            obj: i32,
            a_mat: *const super::precision_kinds::$Port_kinds::Port_rck,
            a_dev: &mut core::mem::MaybeUninit<isize>,
            lda: i32,
            na: i32,
            nblk: i32,
            nbw: i32,
            matrixCols: i32,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            communicator: i32,
            ab: &mut super::precision_kinds::$Port_kinds::Port_matrix,
            useGPU: bool,
        ) {
            use super::elpa2_determine_workload::elpa2_workload::divide_band;
            use super::elpa_utilities::local_index;
            use super::precision_kinds::{Port_case_conjg, Port_case_text, $Port_kinds::*};
            use crate::port_elpa::*;
            let Port_site = |Port_line| {
                Port_allocate_at(
                    Port_case_text!($Port_CASE, "./elpa-2018.05.001/mod_redist_band_", ".F90"),
                    Port_line,
                )
            };
            let _ = (a_dev, matrixCols, useGPU);
            let (mut my_pe, mut n_pes, mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) =
                (0, 0, 0, 0, 0, 0, 0);
            mpi_comm_rank(communicator, &mut my_pe, &mut mpierr);
            mpi_comm_size(communicator, &mut n_pes, &mut mpierr);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            let mut global_id = Port_allocate::<i32>(&[np_rows, np_cols], Port_site(95));
            let mut global_id_tmp = Port_allocate::<i32>(&[np_rows, np_cols], Port_site(97));
            global_id[(my_prow + my_pcol * np_rows) as usize] = my_pe;
            global_id_tmp.copy_from_slice(&global_id);
            mpierr = MPI_Allreduce(
                global_id_tmp.as_ptr().cast(),
                global_id.as_mut_ptr().cast(),
                np_rows * np_cols,
                MPI_INTEGER,
                MPI_SUM,
                MPI_Comm_f2c(communicator),
            );
            drop(global_id_tmp);
            let nblocks_total = (na - 1) / nbw + 1;
            let mut block_limits = Port_allocate::<i32>(&[n_pes + 1], Port_site(114));
            divide_band(obj, nblocks_total, n_pes, &mut block_limits);
            let mut ncnt_s = Port_allocate::<i32>(&[n_pes], Port_site(118));
            let mut nstart_s = Port_allocate::<i32>(&[n_pes], Port_site(119));
            let mut ncnt_r = Port_allocate::<i32>(&[n_pes], Port_site(120));
            let mut nstart_r = Port_allocate::<i32>(&[n_pes], Port_site(121));
            let nfact = nbw / nblk;
            let mut np = 0i32;
            for j in 0..=(na - 1) / nblk {
                if j / nfact == block_limits[(np + 1) as usize] {
                    np += 1;
                }
                if j % np_rows == my_prow {
                    for i in 0..=nfact {
                        if (i + j) % np_cols == my_pcol {
                            ncnt_s[np as usize] += 1;
                        }
                    }
                }
            }
            let mut sbuf = PortArray4::<Port_rck>::Port_new(
                [nblk, nblk, ncnt_s.iter().sum(), 1],
                Port_site(143),
            );
            for i in 1..n_pes {
                nstart_s[i as usize] = nstart_s[(i - 1) as usize] + ncnt_s[(i - 1) as usize];
            }
            let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
            let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
            np = 0;
            for j in 0..=(na - 1) / nblk {
                if j / nfact == block_limits[(np + 1) as usize] {
                    np += 1;
                }
                if j % np_rows == my_prow {
                    for i in 0..=nfact {
                        if (i + j) % np_cols == my_pcol {
                            nstart_s[np as usize] += 1;
                            let js = (j / np_rows) * nblk;
                            let is = ((i + j) / np_cols) * nblk;
                            let jl = nblk.min(l_rows - js);
                            let il = nblk.min(l_cols - is);
                            for Port_c in 1..=il {
                                for Port_r in 1..=jl {
                                    sbuf[(Port_r, Port_c, nstart_s[np as usize], 1)] =
                                        Port_f2!(a_mat,lda;js+Port_r,is+Port_c);
                                }
                            }
                        }
                    }
                }
            }
            for j in block_limits[my_pe as usize] * nfact
                ..=(block_limits[(my_pe + 1) as usize] * nfact - 1).min((na - 1) / nblk)
            {
                let npr = j % np_rows;
                for i in 0..=nfact {
                    let npc = (i + j) % np_cols;
                    np = global_id[(npr + npc * np_rows) as usize];
                    ncnt_r[np as usize] += 1;
                }
            }
            let mut rbuf = PortArray4::<Port_rck>::Port_new(
                [nblk, nblk, ncnt_r.iter().sum(), 1],
                Port_site(190),
            );
            for Port_n in &mut ncnt_s {
                *Port_n = *Port_n * nblk * nblk;
            }
            nstart_s[0] = 0;
            for i in 1..n_pes {
                nstart_s[i as usize] = nstart_s[(i - 1) as usize] + ncnt_s[(i - 1) as usize];
            }
            for Port_n in &mut ncnt_r {
                *Port_n = *Port_n * nblk * nblk;
            }
            nstart_r[0] = 0;
            for i in 1..n_pes {
                nstart_r[i as usize] = nstart_r[(i - 1) as usize] + ncnt_r[(i - 1) as usize];
            }
            mpierr = MPI_Alltoallv(
                sbuf.data.as_ptr().cast(),
                ncnt_s.as_ptr(),
                nstart_s.as_ptr(),
                MPI_MATH_DATATYPE_PRECISION_EXPL,
                rbuf.as_mut_ptr().cast(),
                ncnt_r.as_ptr(),
                nstart_r.as_ptr(),
                MPI_MATH_DATATYPE_PRECISION_EXPL,
                MPI_Comm_f2c(communicator),
            );
            for Port_n in &mut ncnt_r {
                *Port_n /= nblk * nblk;
            }
            nstart_r[0] = 0;
            for i in 1..n_pes {
                nstart_r[i as usize] = nstart_r[(i - 1) as usize] + ncnt_r[(i - 1) as usize];
            }
            // Every buf cell below is assigned from the received blocks before use.
            let mut buf = Port_matrix::Port_new((nfact + 1) * nblk, nblk, Port_site(228));
            let n_off = block_limits[my_pe as usize] * nbw;
            for j in block_limits[my_pe as usize] * nfact
                ..=(block_limits[(my_pe + 1) as usize] * nfact - 1).min((na - 1) / nblk)
            {
                let npr = j % np_rows;
                for i in 0..=nfact {
                    let npc = (i + j) % np_cols;
                    np = global_id[(npr + npc * np_rows) as usize];
                    nstart_r[np as usize] += 1;
                    for Port_c in 1..=nblk {
                        for Port_r in 1..=nblk {
                            buf[(i * nblk + Port_r, Port_c)] = Port_case_conjg!(
                                $Port_CASE,
                                rbuf[(Port_c, Port_r, nstart_r[np as usize], 1)]
                            );
                        }
                    }
                }
                for i in 1..=nblk.min(na - j * nblk) {
                    for Port_r in 1..=nbw + 1 {
                        ab[(Port_r, i + j * nblk - n_off)] = buf[(i + Port_r - 1, i)];
                    }
                }
            }
            drop((ncnt_s, nstart_s));
            drop((ncnt_r, nstart_r));
            drop(global_id);
            drop(block_limits);
            drop((sbuf, rbuf, buf));
        }
    };
}

Port_redist_band!(redist_band_real_double, REALCASE, Port_real_double);
Port_redist_band!(redist_band_complex_double, COMPLEXCASE, Port_complex_double);
