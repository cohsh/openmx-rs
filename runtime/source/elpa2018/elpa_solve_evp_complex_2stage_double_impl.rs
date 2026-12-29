// Original notice from elpa-2018.05.001/elpa_solve_evp_complex_2stage_double_impl.F90:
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
//! Bundled ELPA elpa_solve_evp_complex_2stage_double_impl.F90.
//! see the ELPA terms in NOTICE.md; copyright the original ELPA consortium.
//! Original complex/double distributed two-stage solver with its OpenMP workers and generic
//! kernel.
#![allow(
    non_snake_case,
    unused_assignments,
    clippy::too_many_arguments,
    clippy::assign_op_pattern
)]
use super::elpa1_compute_complex::*;
use super::elpa1_compute_real::*;
use super::elpa2_compute_complex::*;
use super::elpa_utilities::local_index;
use super::fortran_constants::ELPA_2STAGE_COMPLEX_GENERIC;
use super::precision_kinds::Port_complex_double::{ONE, THRESHOLD};
use crate::port_elpa::MPI_REAL8 as MPI_REAL_PRECISION;
use crate::port_elpa::*;
use core::mem::MaybeUninit;

/// Original Fortran subroutine; Rust ownership/optional-pointer lowering is
/// separate from the external ABI adapter below.
/// # Safety
/// Uphold the crate raw-source/native-MPI contract. The original reached input
/// extents are initialized; output arrays have their original writable shape.
pub unsafe fn elpa_solve_evp_complex_2stage_double_impl(
    na: i32,
    nev: &mut i32,
    a: *mut PortPair,
    lda: i32,
    ev: *mut f64,
    q: *mut PortPair,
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
        *ev = (*a).r;
        if !eigenvalues_only {
            *q = ONE;
        }
        return;
    }
    if *nev == 0 {
        *nev = 1;
        eigenvalues_only = true;
    }
    let kernel = ELPA_2STAGE_COMPLEX_GENERIC;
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
    let q_dummy = if eigenvalues_only {
        Some(Port_allocate::<PortPair>(
            &[lda, matrixCols],
            Port_allocate_at(
                "./elpa-2018.05.001/elpa_solve_evp_complex_2stage_double_impl.F90",
                260,
            ),
        ))
    } else {
        None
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
            nbw = (31 / nblk + 1) * nblk;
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
    let mut tmat = PortArray4::<PortPair>::Port_new(
        [nbw, nbw, num_blocks, 1],
        "solve_evp_complex_2stage_double: error when allocating tmat ",
    );
    do_bandred = true;
    do_solve_tridi = true;
    do_trans_to_band = true;
    do_trans_to_full = true;
    let mut a_dev = MaybeUninit::uninit();
    let mut tmat_dev = MaybeUninit::uninit();
    let mut q_dev = MaybeUninit::uninit();
    if do_bandred {
        bandred_complex_double(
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
            nrThreads,
        );
        if !success {
            return;
        }
    }
    let mut e: Vec<f64> = Port_allocate(
        &[na],
        "solve_evp_complex_2stage_double : error when allocating e ",
    );
    let mut hh_trans = None;
    if do_tridiag {
        tridiag_band_complex_double(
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
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let l_cols_nev = local_index(*nev, my_pcol, np_cols, nblk, -1);
    let mut q_real: Vec<f64> = Port_allocate(
        &[l_rows, l_cols],
        "solve_evp_complex_2stage: error when allocating q_real",
    );
    if do_solve_tridi {
        solve_tridi_double(
            obj,
            na,
            *nev,
            ev,
            e.as_mut_ptr(),
            q_real.as_mut_ptr(),
            l_rows,
            nblk,
            matrixCols,
            mpi_comm_rows,
            mpi_comm_cols,
            do_useGPU_solve_tridi,
            wantDebug,
            &mut success,
            nrThreads,
        );
        if !success {
            return;
        }
    }
    Port_deallocate(
        Some(e),
        "solve_evp_complex_2stage: error when deallocating e ",
    );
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
        // q(1:l_rows,1:l_cols_nev) = q_real(...): the nev eigenvector columns
        // written by solve_tridi, with zero imaginary parts.
        let Port_q_real = q_real.as_ptr();
        for Port_c in 1..=l_cols_nev {
            for Port_r in 1..=l_rows {
                Port_f2!(q,ldq;Port_r,Port_c) = PortPair {
                    r: Port_f2!(Port_q_real,l_rows;Port_r,Port_c),
                    i: 0.0,
                };
            }
        }
        Port_deallocate(
            Some(q_real),
            "solve_evp_complex_2stage: error when deallocating q_real",
        );
        trans_ev_tridi_to_band_complex_double(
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
            "solve_evp_complex_2stage_double : error when deallocating hh_trans ",
        );
    }
    if do_trans_to_full {
        trans_ev_band_to_full_complex_double(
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
        );
        Port_deallocate(
            Some(tmat),
            "solve_evp_complex_2stage_double : error when deallocating tmat",
        );
    }
    if eigenvalues_only {
        Port_deallocate(
            q_dummy,
            "solve_evp_complex_1stage_double: error when deallocating q_dummy ",
        );
    }
    let _ = (gpu, useGPU);
}

/// Additional Rust-only GNU Fortran ABI adapter; it contains no numerical body.
/// The complex(kind=8) arrays a and q arrive as interleaved real/imaginary doubles.
/// # Safety
/// Scalar arguments are live initialized Fortran INTEGERs. Arrays and native
/// MPI handles meet the original subroutine and crate raw-source contracts.
#[unsafe(export_name = "elpa_solve_evp_complex_2stage_double_impl_")]
pub unsafe extern "C" fn Port_elpa_solve_evp_complex_2stage_double_impl(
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
    elpa_solve_evp_complex_2stage_double_impl(
        *na,
        &mut *nev,
        a.cast(),
        *lda,
        ev,
        q.cast(),
        *ldq,
        *nblk,
        *matrixCols,
        *mpi_comm_rows,
        *mpi_comm_cols,
        *mpi_comm_all,
    );
}
