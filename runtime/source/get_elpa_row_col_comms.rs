// Original source/get_elpa_row_col_comms.f90 (ELPA helper bundled with OpenMX).
// !-------------------------------------------------------------------------------
// ! get_elpa_row_col_comms:
// ! All ELPA routines need MPI communicators for communicating within
// ! rows or columns of processes, these are set here.
// ! mpi_comm_rows/mpi_comm_cols can be free'd with MPI_Comm_free if not used any more.
// !
// !  Parameters
// !
// !  mpi_comm_global   Global communicator for the calculations (in)
// !
// !  my_prow           Row coordinate of the calling process in the process grid (in)
// !
// !  my_pcol           Column coordinate of the calling process in the process grid (in)
// !
// !  mpi_comm_rows     Communicator for communicating within rows of processes (out)
// !
// !  mpi_comm_cols     Communicator for communicating within columns of processes (out)
// !
// !-------------------------------------------------------------------------------
//! The original makefile builds no target with this external subroutine and no
//! original source calls it (`elpa1.f90` keeps its public statement commented).
//! The original `use ELPA1` supplies no entity used by the body. The external
//! Fortran entry `get_elpa_row_col_comms_` is retained for drivers; MPI is the
//! external library, reached through the same handle conversion as the
//! Fortran binding of `mpi_comm_split`.
#![allow(non_snake_case, clippy::missing_safety_doc)]
use crate::port_elpa::{c_int, MPI_Comm, MPI_Comm_c2f, MPI_Comm_f2c};

extern "C" {
    fn MPI_Comm_split(comm: MPI_Comm, color: c_int, key: c_int, newcomm: *mut MPI_Comm) -> c_int;
}

/// One original `call mpi_comm_split(comm, color, key, newcomm, ierror)` with
/// Fortran integer handles: the new handle is stored only on success.
unsafe fn Port_mpi_comm_split(
    Port_comm: c_int,
    Port_color: c_int,
    Port_key: c_int,
    Port_newcomm: &mut c_int,
    Port_ierror: &mut c_int,
) {
    let mut Port_handle: MPI_Comm = core::ptr::null_mut();
    *Port_ierror = MPI_Comm_split(
        MPI_Comm_f2c(Port_comm),
        Port_color,
        Port_key,
        &mut Port_handle,
    );
    if *Port_ierror == 0 {
        *Port_newcomm = MPI_Comm_c2f(Port_handle);
    }
}

pub unsafe fn get_elpa_row_col_comms(
    mpi_comm_global: i32,
    my_prow: i32,
    my_pcol: i32,
    mpi_comm_rows: &mut i32,
    mpi_comm_cols: &mut i32,
) {
    let mut mpierr: i32 = 0;

    // mpi_comm_rows is used for communicating WITHIN rows, i.e. all processes
    // having the same column coordinate share one mpi_comm_rows.
    // So the "color" for splitting is my_pcol and the "key" is my row coordinate.
    // Analogous for mpi_comm_cols

    Port_mpi_comm_split(
        mpi_comm_global,
        my_pcol,
        my_prow,
        mpi_comm_rows,
        &mut mpierr,
    );
    Port_mpi_comm_split(
        mpi_comm_global,
        my_prow,
        my_pcol,
        mpi_comm_cols,
        &mut mpierr,
    );
}

/// GNU Fortran ABI of the original external subroutine (arguments by address).
#[unsafe(export_name = "get_elpa_row_col_comms_")]
pub unsafe extern "C" fn Port_get_elpa_row_col_comms(
    mpi_comm_global: *const i32,
    my_prow: *const i32,
    my_pcol: *const i32,
    mpi_comm_rows: *mut i32,
    mpi_comm_cols: *mut i32,
) {
    get_elpa_row_col_comms(
        *mpi_comm_global,
        *my_prow,
        *my_pcol,
        &mut *mpi_comm_rows,
        &mut *mpi_comm_cols,
    );
}
