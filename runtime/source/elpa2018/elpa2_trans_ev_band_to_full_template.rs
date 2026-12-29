// Original notice from elpa-2018.05.001/elpa2_trans_ev_band_to_full_template.F90:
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
// !    This particular source code file contains additions, changes and
// !    enhancements authored by Intel Corporation which is not part of
// !    the ELPA consortium.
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
//! Bundled ELPA elpa2_trans_ev_band_to_full_template.F90, see the ELPA terms in NOTICE.md.
//! Copyright: the original ELPA consortium; see the original COPYING.
//! The blocked CPU backtransform (BAND_TO_FULL_BLOCKING, t_blocking = 3) for
//! block-cyclic row/column grids with the original broadcasts and reductions.
//! elpa2_compute_real.F90 and elpa2_compute_complex.F90 include it.

/// `useQr` is an argument of the real case only.
macro_rules! Port_trans_ev_band_to_full {
    ($Port_name:ident, $Port_CASE:ident, $Port_kinds:ident $(, $useQr:ident)?) => {
        #[allow(clippy::too_many_arguments)]
        pub(crate) unsafe fn $Port_name(
            obj: i32,
            na: i32,
            nqc: i32,
            nblk: i32,
            nbw: i32,
            a_mat: *mut super::precision_kinds::$Port_kinds::Port_rck,
            a_dev: &mut core::mem::MaybeUninit<isize>,
            lda: i32,
            tmat: &mut crate::port_elpa::PortArray4<super::precision_kinds::$Port_kinds::Port_rck>,
            tmat_dev: &mut core::mem::MaybeUninit<isize>,
            q_mat: *mut super::precision_kinds::$Port_kinds::Port_rck,
            q_dev: &mut core::mem::MaybeUninit<isize>,
            ldq: i32,
            matrixCols: i32,
            numBlocks: i32,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            useGPU: bool
            $(, $useQr: bool)?,
        ) {
            use super::elpa_utilities::{local_index, pcol, prow};
            use super::precision_kinds::Port_case_text;
            use super::precision_kinds::$Port_kinds::*;
            use crate::port_elpa::*;
            macro_rules! Port_text {
                ($Port_after:expr) => {
                    Port_case_text!($Port_CASE, "trans_ev_band_to_full_", $Port_after)
                };
            }
            let _ = (obj, a_dev, tmat_dev, q_dev, matrixCols, numBlocks $(, $useQr)?);
            let gpuString = if useGPU { "_gpu" } else { "" };
            let blocking_factor = 3;
            let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            let max_blocks_row = ((na - 1) / nblk) / np_rows + 1;
            let max_blocks_col = ((nqc - 1) / nblk) / np_cols + 1;
            let max_local_rows = max_blocks_row * nblk;
            let max_local_cols = max_blocks_col * nblk;
            if useGPU {
                Port_failure(Port_text!(": error when allocating tmp1 "), &PORT_UNSET_MESSAGE)
            }
            let t_blocking = blocking_factor;
            let cwy_blocking = t_blocking * nbw;
            let mut tmp1: Vec<Port_rck> = Port_allocate(
                &[max_local_cols, cwy_blocking],
                Port_text!(": error when allocating tmp1 "),
            );
            let mut tmp2: Vec<Port_rck> = Port_allocate(
                &[max_local_cols, cwy_blocking],
                Port_text!(": error when allocating tmp2 "),
            );
            let mut hvb: Vec<Port_rck> = Port_allocate(
                &[max_local_rows, cwy_blocking],
                Port_text!(": error when allocating hvb "),
            );
            let mut hvm = Port_allocate_matrix!(
                Port_matrix(max_local_rows, cwy_blocking),
                Port_text!(": error when allocating hvm ")
            );
            let mut tmat_complete = Port_allocate_matrix!(
                Port_matrix(cwy_blocking, cwy_blocking),
                Port_text!(": error when allocating tmat_complete ")
            );
            let mut t_tmp = Port_allocate_matrix!(
                Port_matrix(cwy_blocking, nbw),
                Port_text!(": error when allocating t_tmp ")
            );
            let mut t_tmp2 = Port_allocate_matrix!(
                Port_matrix(cwy_blocking, nbw),
                Port_text!(": error when allocating t_tmp2 ")
            );
            let l_cols = local_index(nqc, my_pcol, np_cols, nblk, -1);
            for istep in 1..=((na - 1) / nbw - 1) / t_blocking + 1 {
                let n_cols = if na < cwy_blocking {
                    0i32.max(na - nbw)
                } else {
                    na.min(istep * cwy_blocking + nbw) - (istep - 1) * cwy_blocking - nbw
                };
                if na < cwy_blocking && n_cols == 0 {
                    break;
                }
                let mut nb = 0;
                let mut ns = 0;
                for lc in 1..=n_cols {
                    let ncol = (istep - 1) * cwy_blocking + nbw + lc;
                    let nrow = ncol - nbw;
                    let l_rows = local_index(nrow - 1, my_prow, np_rows, nblk, -1);
                    let l_colh = local_index(ncol, my_pcol, np_cols, nblk, -1);
                    if my_pcol == pcol(ncol, nblk, np_cols) {
                        for Port_r in 1..=l_rows {
                            hvb[(nb + Port_r - 1) as usize] = Port_f2!(a_mat,lda;Port_r,l_colh);
                        }
                    }
                    nb = nb + l_rows;
                    if lc == n_cols || ncol % nblk == 0 {
                        mpierr = MPI_Bcast(
                            hvb.as_mut_ptr().add(ns as usize).cast(),
                            nb - ns,
                            MPI_MATH_DATATYPE_PRECISION,
                            pcol(ncol, nblk, np_cols),
                            MPI_Comm_f2c(mpi_comm_cols),
                        );
                        ns = nb;
                    }
                }
                nb = 0;
                for lc in 1..=n_cols {
                    let nrow = (istep - 1) * cwy_blocking + lc;
                    let l_rows = local_index(nrow - 1, my_prow, np_rows, nblk, -1);
                    for Port_r in 1..=l_rows {
                        hvm[(Port_r, lc)] = hvb[(nb + Port_r - 1) as usize];
                    }
                    if my_prow == prow(nrow, nblk, np_rows) {
                        hvm[(l_rows + 1, lc)] = ONE;
                    }
                    nb = nb + l_rows;
                }
                let l_rows = local_index(
                    na.min((istep + 1) * cwy_blocking),
                    my_prow,
                    np_rows,
                    nblk,
                    -1,
                );
                for Port_c in 1..=cwy_blocking {
                    for Port_r in 1..=cwy_blocking {
                        tmat_complete[(Port_r, Port_c)] = ZERO;
                    }
                }
                for i in 1..=t_blocking {
                    let t_cols = nbw.min(n_cols - (i - 1) * nbw);
                    if t_cols <= 0 {
                        break;
                    }
                    let t_rows = (i - 1) * nbw;
                    for Port_c in 1..=t_cols {
                        for Port_r in 1..=t_cols {
                            tmat_complete[(t_rows + Port_r, t_rows + Port_c)] =
                                tmat[(Port_r, Port_c, (istep - 1) * t_blocking + i, 1)];
                        }
                    }
                    if i > 1 {
                        PRECISION_GEMM(
                            BLAS_TRANS_OR_CONJ[0],
                            b'N',
                            t_rows,
                            t_cols,
                            l_rows,
                            ONE,
                            hvm.as_ptr(),
                            max_local_rows,
                            hvm.as_ptr().add(((i - 1) * nbw * max_local_rows) as usize),
                            max_local_rows,
                            ZERO,
                            t_tmp.as_mut_ptr(),
                            cwy_blocking,
                        );
                        mpierr = MPI_Allreduce(
                            t_tmp.as_ptr().cast(),
                            t_tmp2.as_mut_ptr().cast(),
                            cwy_blocking * nbw,
                            MPI_MATH_DATATYPE_PRECISION,
                            MPI_SUM,
                            MPI_Comm_f2c(mpi_comm_rows),
                        );
                        PRECISION_TRMM(
                            b"L".as_ptr(),
                            b"U".as_ptr(),
                            b"N".as_ptr(),
                            b"N".as_ptr(),
                            &t_rows,
                            &t_cols,
                            &ONE,
                            tmat_complete.as_ptr(),
                            &cwy_blocking,
                            t_tmp2.as_mut_ptr(),
                            &cwy_blocking,
                            1,
                            1,
                            1,
                            1,
                        );
                        PRECISION_TRMM(
                            b"R".as_ptr(),
                            b"U".as_ptr(),
                            b"N".as_ptr(),
                            b"N".as_ptr(),
                            &t_rows,
                            &t_cols,
                            &-ONE,
                            tmat_complete
                                .as_ptr()
                                .add((t_rows + t_rows * cwy_blocking) as usize),
                            &cwy_blocking,
                            t_tmp2.as_mut_ptr(),
                            &cwy_blocking,
                            1,
                            1,
                            1,
                            1,
                        );
                        for Port_c in 1..=t_cols {
                            for Port_r in 1..=t_rows {
                                tmat_complete[(Port_r, t_rows + Port_c)] = t_tmp2[(Port_r, Port_c)];
                            }
                        }
                    }
                }
                if l_rows > 0 {
                    PRECISION_GEMM(
                        BLAS_TRANS_OR_CONJ[0],
                        b'N',
                        n_cols,
                        l_cols,
                        l_rows,
                        ONE,
                        hvm.as_ptr(),
                        hvm.rows,
                        q_mat,
                        ldq,
                        ZERO,
                        tmp1.as_mut_ptr(),
                        n_cols,
                    );
                } else {
                    for Port_r in 1..=l_cols * n_cols {
                        tmp1[(Port_r - 1) as usize] = ZERO;
                    }
                }
                mpierr = MPI_Allreduce(
                    tmp1.as_ptr().cast(),
                    tmp2.as_mut_ptr().cast(),
                    n_cols * l_cols,
                    MPI_MATH_DATATYPE_PRECISION,
                    MPI_SUM,
                    MPI_Comm_f2c(mpi_comm_rows),
                );
                if l_rows > 0 {
                    PRECISION_TRMM(
                        b"L".as_ptr(),
                        b"U".as_ptr(),
                        BLAS_TRANS_OR_CONJ.as_ptr(),
                        b"N".as_ptr(),
                        &n_cols,
                        &l_cols,
                        &ONE,
                        tmat_complete.as_ptr(),
                        &cwy_blocking,
                        tmp2.as_mut_ptr(),
                        &n_cols,
                        1,
                        1,
                        1,
                        1,
                    );
                    PRECISION_GEMM(
                        b'N',
                        b'N',
                        l_rows,
                        l_cols,
                        n_cols,
                        -ONE,
                        hvm.as_ptr(),
                        hvm.rows,
                        tmp2.as_ptr(),
                        n_cols,
                        ONE,
                        q_mat,
                        ldq,
                    );
                }
            }
            Port_deallocate(
                Some((tmp1, tmp2, hvb)),
                Port_text!(": error when deallocating tmp1 tmp2 hvb "),
            );
            Port_deallocate_named!(Port_text; hvm);
            if !useGPU {
                Port_deallocate(
                    Some((tmat_complete, t_tmp, t_tmp2)),
                    Port_text!(": error when deallocating tmat_complete, t_tmp, t_tmp2 "),
                );
            }
        }
    };
}
pub(crate) use Port_trans_ev_band_to_full;
