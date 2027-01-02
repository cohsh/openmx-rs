// Original notice from elpa-2018.05.001/elpa_solve_evp_real_2stage_double_impl.F90:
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
// !
// ! ELPA1 -- Faster replacements for ScaLAPACK symmetric eigenvalue routines
// !
// ! Copyright of the original code rests with the authors inside the ELPA
// ! consortium. The copyright of any additional modifications shall rest
// ! with their original authors, but shall adhere to the licensing terms
// ! distributed along with the original code in the file "COPYING".
//
//! Bundled ELPA elpa_solve_evp_real_2stage_double_impl.F90.
//! see the ELPA terms in NOTICE.md; copyright the original ELPA consortium.
//! Original real/double distributed two-stage solver with its OpenMP workers and generic kernel.
#![allow(
    non_snake_case,
    unused_assignments,
    clippy::too_many_arguments,
    clippy::assign_op_pattern
)]
use super::elpa2_compute_real::*;

// The CPU distribution instantiates the same Fortran driver twice. Keep the
// ABI entries in their respective modules and select the arithmetic at expansion.
macro_rules! Port_solve_evp_2stage {
    ($Port_name:ident, $Port_entry:ident, $Port_symbol:literal,
     $Port_CASE:ident, $Port_kinds:ident, $Port_kernel:ident,
     $Port_bandred:ident, $Port_tridiag:ident, $Port_to_band:ident, $Port_to_full:ident
     $(, $useQRActual:ident)?) => {
        /// Solve the distributed eigenproblem with the original generic CPU kernel.
        /// # Safety
        /// The matrix storage, optional output and MPI handles must satisfy the
        /// original Fortran array and communicator contracts on every rank.
        pub unsafe fn $Port_name(
            na: i32,
            nev: &mut i32,
            a: *mut super::precision_kinds::$Port_kinds::Port_rck,
            lda: i32,
            ev: *mut f64,
            q: *mut super::precision_kinds::$Port_kinds::Port_rck,
            ldq: i32,
            nblk: i32,
            matrixCols: i32,
            mpi_comm_rows: i32,
            mpi_comm_cols: i32,
            mpi_comm_all: i32,
        ) {
            use super::elpa1_compute_real::solve_tridi_double;
            use super::elpa_utilities::local_index;
            use super::fortran_constants::$Port_kernel;
            use super::precision_kinds::{Port_case, Port_case_text, $Port_kinds::{ONE, THRESHOLD, Port_rck}};
            use crate::port_elpa::MPI_REAL8 as MPI_REAL_PRECISION;
            use crate::port_elpa::*;
            use core::mem::MaybeUninit;

            macro_rules! Port_text {
                ($Port_after:expr) => {
                    Port_case_text!($Port_CASE, "solve_evp_", $Port_after)
                };
            }

            let obj = 1;
            let nrThreads = omp_get_max_threads();
            let mut success = true;
            let mut eigenvalues_only = q.is_null();
            let (mut my_pe, mut n_pes, mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) =
                (0, 0, 0, 0, 0, 0, 0);
            mpi_comm_rank(mpi_comm_all, &mut my_pe, &mut mpierr);
            mpi_comm_size(mpi_comm_all, &mut n_pes, &mut mpierr);
            mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
            mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
            mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
            mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
            if na == 1 {
                *ev = Port_case!($Port_CASE, { *a }, { (*a).r });
                if !eigenvalues_only {
                    *q = ONE;
                }
                return;
            }
            if *nev == 0 {
                *nev = 1;
                eigenvalues_only = true;
            }
            let kernel = $Port_kernel;
            let gpu = 0;
            let useGPU = false;
            let do_useGPU = false;
            let do_useGPU_bandred = do_useGPU;
            let do_useGPU_tridiag_band = do_useGPU;
            let do_useGPU_solve_tridi = do_useGPU;
            let do_useGPU_trans_ev_tridi_to_band = do_useGPU;
            let do_useGPU_trans_ev_band_to_full = do_useGPU;
            let debug = 0;
            let wantDebug = debug == 1;
            $(
                let qr = 0;
                let useQR = qr == 1;
                let $useQRActual = useQR;
                if $useQRActual && na % 2 != 0 {
                    Port_write!(output_unit, None; "Do not use QR-decomposition for this matrix and blocksize.");
                    success = false;
                    return;
                }
            )?
            let mut q_dummy = if eigenvalues_only {
                Some(Port_allocate::<Port_rck>(
                    &[lda, matrixCols],
                    Port_allocate_at(
                        Port_case_text!($Port_CASE, "./elpa-2018.05.001/elpa_solve_evp_", "_2stage_double_impl.F90"),
                        Port_case!($Port_CASE, { 259 }, { 260 }),
                    ),
                ))
            } else {
                None
            };
            Port_case! { $Port_CASE, {
                let q_actual = q_dummy.as_mut().map_or(q, Vec::as_mut_ptr);
            }, {} }
            let mut do_bandred = true;
            let do_tridiag = true;
            let mut do_solve_tridi = true;
            let mut do_trans_to_band = true;
            let mut do_trans_to_full = true;
            if eigenvalues_only {
                do_trans_to_band = false;
                do_trans_to_full = false;
            }
            let mut nbw = 0;
            if nbw == 0 {
                if do_useGPU {
                    nbw = nblk;
                } else {
                    nbw = (Port_case!($Port_CASE, { 63 }, { 31 }) / nblk + 1) * nblk;
                }
            } else if nbw % nblk != 0 {
                Port_write!(output_unit, None; "Specified bandwidth ", nbw,
                            " has to be mutiple of the blocksize ", nblk, ". Aborting...");
                success = false;
                return;
            }
            let num_blocks = (na - 1) / nbw + 1;
            let mut tmat = PortArray4::<Port_rck>::Port_new(
                [nbw, nbw, num_blocks, 1],
                Port_text!("_2stage_double: error when allocating tmat "),
            );
            do_bandred = true;
            do_solve_tridi = true;
            do_trans_to_band = true;
            do_trans_to_full = true;
            let mut a_dev = MaybeUninit::uninit();
            let mut tmat_dev = MaybeUninit::uninit();
            let mut q_dev = MaybeUninit::uninit();
            if do_bandred {
                $Port_bandred(
                    obj, na, a, &mut a_dev, lda, nblk, nbw, matrixCols, num_blocks,
                    mpi_comm_rows, mpi_comm_cols, &mut tmat, &mut tmat_dev, wantDebug,
                    do_useGPU_bandred, &mut success, $($useQRActual,)? nrThreads,
                );
                if !success {
                    return;
                }
            }
            let mut e: Vec<f64> = Port_allocate(
                &[na],
                Port_text!("_2stage_double : error when allocating e "),
            );
            let mut hh_trans = None;
            if do_tridiag {
                $Port_tridiag(
                    obj, na, nbw, nblk, a, &mut a_dev, lda, ev, e.as_mut_ptr(), matrixCols,
                    &mut hh_trans, mpi_comm_rows, mpi_comm_cols, mpi_comm_all,
                    do_useGPU_tridiag_band, wantDebug, nrThreads,
                );
                mpierr = MPI_Bcast(ev.cast(), na, MPI_REAL_PRECISION, 0, MPI_Comm_f2c(mpi_comm_all));
                mpierr = MPI_Bcast(e.as_mut_ptr().cast(), na, MPI_REAL_PRECISION, 0, MPI_Comm_f2c(mpi_comm_all));
            }
            let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
            let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
            let l_cols_nev = local_index(*nev, my_pcol, np_cols, nblk, -1);
            Port_case! { $Port_CASE, {}, {
                let mut q_real: Vec<f64> = Port_allocate(
                    &[l_rows, l_cols],
                    Port_text!("_2stage: error when allocating q_real"),
                );
            } }
            if do_solve_tridi {
                Port_case! { $Port_CASE, {
                    // The noncontiguous q(1:lda,1:matrixCols) section is packed
                    // before the call, but solve_tridi still uses ldq as stride.
                    let Port_copied = !eigenvalues_only && ldq != lda && lda > 0 && matrixCols > 0;
                    let Port_bad_section = Port_copied
                        && (ldq < lda || Port_array_extent::<f64>(&[ldq, matrixCols]).is_none());
                    let Port_outside = l_rows > 0 && l_cols > 0
                        && (ldq < l_rows || Port_array_extent::<f64>(&[lda, matrixCols]).is_none_or(
                            |(Port_len, _)| Port_offset2(ldq, l_rows, l_cols) as usize >= Port_len,
                        ));
                    if Port_bad_section || Port_outside {
                        Port_unsupported("solve_tridi outside q(1:lda,1:matrixCols)")
                    }
                    let mut Port_copy = Port_copied.then(|| Port_zeros::<f64>(&[lda, matrixCols]));
                    let Port_q = Port_copy.as_mut().map_or(q_actual, Vec::as_mut_ptr);
                    let Port_ldq = ldq;
                }, {
                    let Port_q = q_real.as_mut_ptr();
                    let Port_ldq = l_rows;
                } }
                solve_tridi_double(
                    obj, na, *nev, ev, e.as_mut_ptr(), Port_q, Port_ldq, nblk, matrixCols,
                    mpi_comm_rows, mpi_comm_cols, do_useGPU_solve_tridi, wantDebug, &mut success, nrThreads,
                );
                Port_case! { $Port_CASE, {
                    if let Some(Port_buffer) = Port_copy {
                        // solve_tridi writes only the local rows at stride ldq. At
                        // stride lda the next column would start in unwritten padding.
                        if success && l_rows > 0 && l_cols_nev > 1 {
                            Port_unsupported("backtransform reads unwritten q_actual padding")
                        }
                        Port_copy_columns(Port_buffer.as_ptr(), lda, q, ldq, lda, matrixCols);
                    }
                }, {} }
                if !success {
                    return;
                }
            }
            Port_deallocate(Some(e), Port_text!("_2stage: error when deallocating e "));
            if eigenvalues_only {
                do_trans_to_band = false;
                do_trans_to_full = false;
            } else {
                let mut check_pd = 0;
                if check_pd == 1 {
                    check_pd = 0;
                    for i in 1..=na {
                        if *ev.offset((i - 1) as isize) > THRESHOLD {
                            check_pd = check_pd + 1;
                        }
                    }
                    do_trans_to_band = check_pd < na;
                    do_trans_to_full = do_trans_to_band;
                }
            }
            if do_trans_to_band {
                if l_rows > 0 && l_cols_nev > 0 {
                    if ldq < l_rows || l_cols_nev > l_cols || l_cols_nev > matrixCols
                        || Port_array_extent::<Port_rck>(&[ldq, matrixCols]).is_none()
                    {
                        Port_unsupported("eigenvectors outside q(ldq,matrixCols)")
                    }
                }
                Port_case! { $Port_CASE, {}, {
                    for Port_c in 1..=l_cols_nev {
                        for Port_r in 1..=l_rows {
                            Port_f2!(q,ldq;Port_r,Port_c) = PortPair {
                                r: q_real[Port_offset2(l_rows, Port_r, Port_c) as usize],
                                i: 0.0,
                            };
                        }
                    }
                    Port_deallocate(Some(q_real), Port_text!("_2stage: error when deallocating q_real"));
                } }
                $Port_to_band(
                    obj, na, *nev, nblk, nbw, q, &mut q_dev, ldq, matrixCols, hh_trans.as_ref().unwrap(),
                    mpi_comm_rows, mpi_comm_cols, wantDebug, do_useGPU_trans_ev_tridi_to_band,
                    nrThreads, &mut success, kernel,
                );
                if !success {
                    return;
                }
                Port_deallocate(hh_trans.take(), Port_text!("_2stage_double : error when deallocating hh_trans "));
            }
            if do_trans_to_full {
                $Port_to_full(
                    obj, na, *nev, nblk, nbw, a, &mut a_dev, lda, &mut tmat, &mut tmat_dev,
                    q, &mut q_dev, ldq, matrixCols, num_blocks, mpi_comm_rows, mpi_comm_cols,
                    do_useGPU_trans_ev_band_to_full, $($useQRActual,)?
                );
                Port_deallocate(Some(tmat), Port_text!("_2stage_double : error when deallocating tmat"));
            }
            if eigenvalues_only {
                Port_deallocate(q_dummy, Port_text!("_1stage_double: error when deallocating q_dummy "));
            }
            let _ = (gpu, useGPU);
        }

        /// Additional Rust-only GNU Fortran ABI adapter; it contains no numerical body.
        /// The complex(kind=8) arrays a and q arrive as interleaved real/imaginary doubles.
        /// # Safety
        /// Scalar arguments are live initialized Fortran INTEGERs. Arrays and native
        /// MPI handles meet the original subroutine and crate raw-source contracts.
        #[unsafe(export_name = $Port_symbol)]
        pub unsafe extern "C" fn $Port_entry(
            na: *const i32,
            nev: *mut i32,
            a: *mut f64,
            lda: *const i32,
            ev: *mut f64,
            q: *mut f64,
            ldq: *const i32,
            nblk: *const i32,
            matrixCols: *const i32,
            mpi_comm_rows: *const i32,
            mpi_comm_cols: *const i32,
            mpi_comm_all: *const i32,
        ) {
            $Port_name(
                *na,
                &mut *nev,
                a.cast::<super::precision_kinds::$Port_kinds::Port_rck>(),
                *lda,
                ev,
                q.cast::<super::precision_kinds::$Port_kinds::Port_rck>(),
                *ldq,
                *nblk,
                *matrixCols,
                *mpi_comm_rows,
                *mpi_comm_cols,
                *mpi_comm_all,
            );
        }
    };
}
pub(crate) use Port_solve_evp_2stage;

Port_solve_evp_2stage!(
    elpa_solve_evp_real_2stage_double_impl,
    Port_elpa_solve_evp_real_2stage_double_impl,
    "elpa_solve_evp_real_2stage_double_impl_",
    REALCASE,
    Port_real_double,
    ELPA_2STAGE_REAL_GENERIC,
    bandred_real_double,
    tridiag_band_real_double,
    trans_ev_tridi_to_band_real_double,
    trans_ev_band_to_full_real_double,
    useQRActual
);
