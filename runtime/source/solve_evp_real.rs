//! OpenMX source/solve_evp_real.f90: the ELPA1 driver for the real symmetric
//! eigenvalue problem (ELPA 1.1.2), see the ELPA terms in NOTICE.md. Copyright: the
//! original ELPA consortium; see the original COPYING.
//! The routines of module ELPA1 use the original block-cyclic MPI distribution.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::missing_safety_doc)]
use crate::elpa1::*;
use crate::port_elpa::*;

pub(crate) unsafe fn solve_evp_real(
    na: i32,
    nev: i32,
    a: *mut f64,
    lda: i32,
    ev: *mut f64,
    q: *mut f64,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut my_pcol, mut mpierr) = (0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    const PORT_FILE: &str = "solve_evp_real.f90";
    let mut e = Port_allocate::<f64>(&[na], Port_allocate_at(PORT_FILE, 56));
    let mut tau = Port_allocate::<f64>(&[na], Port_allocate_at(PORT_FILE, 56));
    let mut ttt0 = MPI_Wtime();
    tridiag_real(
        na,
        a,
        lda,
        nblk,
        mpi_comm_rows,
        mpi_comm_cols,
        ev,
        e.as_mut_ptr(),
        tau.as_mut_ptr(),
    );
    let mut ttt1 = MPI_Wtime();
    if my_prow == 0 && my_pcol == 0 && elpa_print_times {
        Port_write!(output_unit, None; "Time tridiag_real :", ttt1 - ttt0);
    }
    time_evp_fwd = ttt1 - ttt0;
    ttt0 = MPI_Wtime();
    solve_tridi(
        na,
        nev,
        ev,
        e.as_mut_ptr(),
        q,
        ldq,
        nblk,
        mpi_comm_rows,
        mpi_comm_cols,
    );
    ttt1 = MPI_Wtime();
    if my_prow == 0 && my_pcol == 0 && elpa_print_times {
        Port_write!(output_unit, None; "Time solve_tridi  :", ttt1 - ttt0);
    }
    time_evp_solve = ttt1 - ttt0;
    ttt0 = MPI_Wtime();
    trans_ev_real(
        na,
        nev,
        a,
        lda,
        tau.as_mut_ptr(),
        q,
        ldq,
        nblk,
        mpi_comm_rows,
        mpi_comm_cols,
    );
    ttt1 = MPI_Wtime();
    if my_prow == 0 && my_pcol == 0 && elpa_print_times {
        Port_write!(output_unit, None; "Time trans_ev_real:", ttt1 - ttt0);
    }
    time_evp_back = ttt1 - ttt0;
    drop((e, tau));
}

/// Additional Rust-only GNU Fortran ABI adapter; it contains no numerical body.
/// # Safety
/// Scalar arguments are live initialized Fortran INTEGERs. Arrays and
/// communicators meet the original subroutine and crate raw-source contracts.
#[unsafe(export_name = "solve_evp_real_")]
pub unsafe extern "C" fn Port_solve_evp_real(
    na: *const i32,
    nev: *const i32,
    a: *mut f64,
    lda: *const i32,
    ev: *mut f64,
    q: *mut f64,
    ldq: *const i32,
    nblk: *const i32,
    mpi_comm_rows: *const i32,
    mpi_comm_cols: *const i32,
) {
    solve_evp_real(
        *na,
        *nev,
        a,
        *lda,
        ev,
        q,
        *ldq,
        *nblk,
        *mpi_comm_rows,
        *mpi_comm_cols,
    );
}
