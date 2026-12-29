//! OpenMX source/solve_evp_complex.f90: the ELPA1 driver for the complex
//! Hermitian eigenvalue problem (ELPA 1.1.2), see the ELPA terms in NOTICE.md. Copyright:
//! the original ELPA consortium; see the original COPYING.
//! The routines of module ELPA1 use the original block-cyclic MPI distribution.
#![allow(non_snake_case, clippy::too_many_arguments, clippy::missing_safety_doc)]
use crate::elpa1::*;
use crate::port_elpa::*;

pub(crate) unsafe fn solve_evp_complex(
    na: i32,
    nev: i32,
    a: *mut PortPair,
    lda: i32,
    ev: *mut f64,
    q: *mut PortPair,
    ldq: i32,
    nblk: i32,
    mpi_comm_rows: i32,
    mpi_comm_cols: i32,
) {
    let (mut my_prow, mut np_rows, mut my_pcol, mut np_cols, mut mpierr) = (0, 0, 0, 0, 0);
    mpi_comm_rank(mpi_comm_rows, &mut my_prow, &mut mpierr);
    mpi_comm_size(mpi_comm_rows, &mut np_rows, &mut mpierr);
    mpi_comm_rank(mpi_comm_cols, &mut my_pcol, &mut mpierr);
    mpi_comm_size(mpi_comm_cols, &mut np_cols, &mut mpierr);
    let l_rows = local_index(na, my_prow, np_rows, nblk, -1);
    let l_cols = local_index(na, my_pcol, np_cols, nblk, -1);
    let l_cols_nev = local_index(nev, my_pcol, np_cols, nblk, -1);
    const PORT_FILE: &str = "solve_evp_complex.f90";
    let mut e = Port_allocate::<f64>(&[na], Port_allocate_at(PORT_FILE, 66));
    let mut tau = Port_allocate::<PortPair>(&[na], Port_allocate_at(PORT_FILE, 66));
    // q_real(l_rows,l_cols): solve_tridi zeroes it before any read.
    let mut q_real = PortMatrix::Port_new(l_rows, l_cols, Port_allocate_at(PORT_FILE, 67));
    let mut ttt0 = MPI_Wtime();
    tridiag_complex(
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
        Port_write!(output_unit, None; "Time tridiag_complex :", ttt1 - ttt0);
    }
    time_evp_fwd = ttt1 - ttt0;
    ttt0 = MPI_Wtime();
    solve_tridi(
        na,
        nev,
        ev,
        e.as_mut_ptr(),
        q_real.as_mut_ptr(),
        l_rows,
        nblk,
        mpi_comm_rows,
        mpi_comm_cols,
    );
    ttt1 = MPI_Wtime();
    if my_prow == 0 && my_pcol == 0 && elpa_print_times {
        Port_write!(output_unit, None; "Time solve_tridi     :", ttt1 - ttt0);
    }
    time_evp_solve = ttt1 - ttt0;
    ttt0 = MPI_Wtime();
    // A real*8 value stored into complex*16 has a zero imaginary part.
    for Port_c in 1..=l_cols_nev {
        for Port_r in 1..=l_rows {
            Port_f2!(q,ldq;Port_r,Port_c) = PortPair {
                r: q_real[(Port_r, Port_c)],
                i: 0.0,
            };
        }
    }
    trans_ev_complex(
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
        Port_write!(output_unit, None; "Time trans_ev_complex:", ttt1 - ttt0);
    }
    time_evp_back = ttt1 - ttt0;
    drop(q_real);
    drop((e, tau));
}

/// Additional Rust-only GNU Fortran ABI adapter; it contains no numerical body.
/// # Safety
/// Scalar arguments are live initialized Fortran INTEGERs. Arrays are
/// complex*16 (two reals each) and meet the original subroutine contract.
#[unsafe(export_name = "solve_evp_complex_")]
pub unsafe extern "C" fn Port_solve_evp_complex(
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
    solve_evp_complex(
        *na,
        *nev,
        a.cast(),
        *lda,
        ev,
        q.cast(),
        *ldq,
        *nblk,
        *mpi_comm_rows,
        *mpi_comm_cols,
    );
}
