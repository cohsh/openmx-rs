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
use super::elpa1_compute_real::*;
use super::elpa2_compute_real::*;
use super::elpa_utilities::local_index;
use super::fortran_constants::ELPA_2STAGE_REAL_GENERIC;
use super::precision_kinds::Port_real_double::{ONE, THRESHOLD};
use crate::port_elpa::MPI_REAL8 as MPI_REAL_PRECISION;
use crate::port_elpa::*;
use core::mem::MaybeUninit;

/// Original Fortran subroutine; Rust ownership/optional-pointer lowering is
/// separate from the external ABI adapter below.
/// # Safety
/// Uphold the crate raw-source/native-MPI contract. The original reached input
/// extents are initialized; output arrays have their original writable shape.
pub unsafe fn elpa_solve_evp_real_2stage_double_impl(
    na: i32,
    nev: &mut i32,
    a: *mut f64,
    lda: i32,
    ev: *mut f64,
    q: *mut f64,
    ldq: i32,
    nblk: i32,
    matrixCols: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
    mpi_comm_all: i32,
) {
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
        *ev = *a;
        if !eigenvalues_only {
            *q = ONE;
        }
        return;
    }
    if *nev == 0 {
        *nev = 1;
        eigenvalues_only = true;
    }
    let kernel = ELPA_2STAGE_REAL_GENERIC;
    let gpu = 0;
    let useGPU = false;
    let do_useGPU = false;
    let do_useGPU_bandred = do_useGPU;
    let do_useGPU_tridiag_band = do_useGPU;
    let do_useGPU_solve_tridi = do_useGPU;
    let do_useGPU_trans_ev_tridi_to_band = do_useGPU;
    let do_useGPU_trans_ev_band_to_full = do_useGPU;
    let qr = 0;
    let useQR = qr == 1;
    let debug = 0;
    let wantDebug = debug == 1;
    let useQRActual = useQR;
    if useQRActual {
        if na % 2 != 0 {
            Port_write!(output_unit, None; "Do not use QR-decomposition for this matrix and blocksize.");
            success = false;
            return;
        }
    }
    let mut q_dummy = if eigenvalues_only {
        Some(Port_allocate::<f64>(
            &[lda, matrixCols],
            Port_allocate_at(
                "./elpa-2018.05.001/elpa_solve_evp_real_2stage_double_impl.F90",
                259,
            ),
        ))
    } else {
        None
    };
    let q_actual = if eigenvalues_only {
        q_dummy.as_mut().unwrap().as_mut_ptr()
    } else {
        q
    };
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
            nbw = (63 / nblk + 1) * nblk;
        }
    } else if nbw % nblk != 0 {
        Port_write!(
            output_unit, None;
            "Specified bandwidth ",
            nbw,
            " has to be mutiple of the blocksize ",
            nblk,
            ". Aborting..."
        );
        success = false;
        return;
    }
    let num_blocks = (na - 1) / nbw + 1;
    // tmat(nbw,nbw,num_blocks); bandred sets every slice it uses before use.
    let mut tmat = PortArray4::<f64>::Port_new(
        [nbw, nbw, num_blocks, 1],
        "solve_evp_real_2stage_double: error when allocating tmat ",
    );
    do_bandred = true;
    do_solve_tridi = true;
    do_trans_to_band = true;
    do_trans_to_full = true;
    let mut a_dev = MaybeUninit::uninit();
    let mut tmat_dev = MaybeUninit::uninit();
    let mut q_dev = MaybeUninit::uninit();
    if do_bandred {
        bandred_real_double(
            obj,
            na,
            a,
            &mut a_dev,
            lda,
            nblk,
            nbw,
            matrixCols,
            num_blocks,
            mpi_comm_rows,
            mpi_comm_cols,
            &mut tmat,
            &mut tmat_dev,
            wantDebug,
            do_useGPU_bandred,
            &mut success,
            useQRActual,
            nrThreads,
        );
        if !success {
            return;
        }
    }
    let mut e: Vec<f64> = Port_allocate(
        &[na],
        "solve_evp_real_2stage_double : error when allocating e ",
    );
    let mut hh_trans = None;
    if do_tridiag {
        tridiag_band_real_double(
            obj,
            na,
            nbw,
            nblk,
            a,
            &mut a_dev,
            lda,
            ev,
            e.as_mut_ptr(),
            matrixCols,
            &mut hh_trans,
            mpi_comm_rows,
            mpi_comm_cols,
            mpi_comm_all,
            do_useGPU_tridiag_band,
            wantDebug,
            nrThreads,
        );
        mpierr = MPI_Bcast(
            ev.cast(),
            na,
            MPI_REAL_PRECISION,
            0,
            MPI_Comm_f2c(mpi_comm_all),
        );
        mpierr = MPI_Bcast(
            e.as_mut_ptr().cast(),
            na,
            MPI_REAL_PRECISION,
            0,
            MPI_Comm_f2c(mpi_comm_all),
        );
    }
    if do_solve_tridi {
        // q_actual is the section q(1:lda,1:matrixCols). Unless ldq is lda, the array argument
        // q(ldq,*) of solve_tridi gets a contiguous copy, which returns to the section after the
        // call. Neither the copy nor q_dummy has room for columns that ldq moves out of it.
        let Port_copied = !eigenvalues_only && ldq != lda && lda > 0 && matrixCols > 0;
        let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
        let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
        // Check both the source section and solve_tridi's last element in the
        // contiguous argument, including ranks with empty local dimensions.
        let Port_bad_section =
            Port_copied && (ldq < lda || Port_array_extent::<f64>(&[ldq, matrixCols]).is_none());
        let Port_outside = l_rows > 0
            && l_cols > 0
            && (ldq < l_rows
                || Port_array_extent::<f64>(&[lda, matrixCols]).is_none_or(|(Port_len, _)| {
                    Port_offset2(ldq, l_rows, l_cols) as usize >= Port_len
                }));
        if Port_bad_section || Port_outside {
            Port_unsupported("solve_tridi outside q(1:lda,1:matrixCols)")
        }
        // q is INTENT(OUT). Gaps between columns at stride ldq can become
        // active rows after unpacking at stride lda. Leave unwritten elements
        // at the reference zero baseline, never import the caller's storage.
        let mut Port_copy = Port_copied.then(|| Port_zeros::<f64>(&[lda, matrixCols]));
        let Port_q = Port_copy.as_mut().map_or(q_actual, Vec::as_mut_ptr);
        solve_tridi_double(
            obj,
            na,
            *nev,
            ev,
            e.as_mut_ptr(),
            Port_q,
            ldq,
            nblk,
            matrixCols,
            mpi_comm_rows,
            mpi_comm_cols,
            do_useGPU_solve_tridi,
            wantDebug,
            &mut success,
            nrThreads,
        );
        if let Some(Port_buffer) = Port_copy {
            Port_copy_columns(Port_buffer.as_ptr(), lda, q, ldq, lda, matrixCols);
        }
        if !success {
            return;
        }
    }
    Port_deallocate(Some(e), "solve_evp_real_2stage: error when deallocating e ");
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
            if check_pd < na {
                do_trans_to_band = true;
                do_trans_to_full = true;
            } else {
                do_trans_to_band = false;
                do_trans_to_full = false;
            }
        }
    }
    if do_trans_to_band {
        trans_ev_tridi_to_band_real_double(
            obj,
            na,
            *nev,
            nblk,
            nbw,
            q,
            &mut q_dev,
            ldq,
            matrixCols,
            hh_trans.as_ref().unwrap(),
            mpi_comm_rows,
            mpi_comm_cols,
            wantDebug,
            do_useGPU_trans_ev_tridi_to_band,
            nrThreads,
            &mut success,
            kernel,
        );
        if !success {
            return;
        }
        Port_deallocate(
            hh_trans.take(),
            "solve_evp_real_2stage_double : error when deallocating hh_trans ",
        );
    }
    if do_trans_to_full {
        trans_ev_band_to_full_real_double(
            obj,
            na,
            *nev,
            nblk,
            nbw,
            a,
            &mut a_dev,
            lda,
            &mut tmat,
            &mut tmat_dev,
            q,
            &mut q_dev,
            ldq,
            matrixCols,
            num_blocks,
            mpi_comm_rows,
            mpi_comm_cols,
            do_useGPU_trans_ev_band_to_full,
            useQRActual,
        );
        Port_deallocate(
            Some(tmat),
            "solve_evp_real_2stage_double : error when deallocating tmat",
        );
    }
    if eigenvalues_only {
        Port_deallocate(
            q_dummy,
            "solve_evp_real_1stage_double: error when deallocating q_dummy ",
        );
    }
    let _ = (gpu, useGPU);
}

/// Additional Rust-only GNU Fortran ABI adapter; it contains no numerical body.
/// # Safety
/// Scalar arguments are live initialized Fortran INTEGERs. Arrays and native
/// MPI handles meet the original subroutine and crate raw-source contracts.
#[unsafe(export_name = "elpa_solve_evp_real_2stage_double_impl_")]
pub unsafe extern "C" fn Port_elpa_solve_evp_real_2stage_double_impl(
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
    elpa_solve_evp_real_2stage_double_impl(
        *na,
        &mut *nev,
        a,
        *lda,
        ev,
        q,
        *ldq,
        *nblk,
        *matrixCols,
        *mpi_comm_rows,
        *mpi_comm_cols,
        *mpi_comm_all,
    );
}
