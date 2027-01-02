//! Original source: source/openmx_api_f08.f90.
//!
//! Fortran 2008 wrapper released by T. Ozaki, 15/April/2026.
//! Converts a Fortran MPI communicator and input filename for openmx_api_f.
//! The compiler adapter below targets the checked GNU Fortran/Open MPI ABI.
#![allow(clippy::needless_late_init)] // Preserve original declarations/assignments.
use crate::port_elpa::{Port_allocate, Port_allocate_at, Port_zero_bytes};
use crate::port_gfortran::Port_size_overflow;
use std::ffi::{c_char, c_int};

/// External Open MPI mpi_f08 communicator representation for this ABI profile.
#[repr(C)]
pub struct MPI_Comm {
    pub MPI_VAL: c_int,
}

const c_null_char: c_char = 0;

// SAFETY: a C character is one byte and its zero representation is c_null_char.
unsafe impl Port_zero_bytes for c_char {}

unsafe extern "C" {
    #[link_name = "openmx_api_f"]
    fn openmx_api_f_c(fcomm: c_int, input_file: *const c_char, nt: c_int) -> c_int;
}

pub(crate) fn Port_len_trim(Port_input_file: &[c_char]) -> c_int {
    let mut Port_n = Port_input_file.len();
    while Port_n > 0 && Port_input_file[Port_n - 1] == b' ' as c_char {
        Port_n -= 1;
    }
    c_int::try_from(Port_n).unwrap_or_else(|_| Port_size_overflow())
}

/// # Safety
/// The original API's live MPI/thread/global-state contract applies. The
/// trimmed filename fits its YOUSO10 buffer; default Fortran integers and
/// characters match C int and C char in the selected compiler ABI.
pub unsafe fn openmx_run(comm: &MPI_Comm, input_file: &[c_char], nt: &c_int) -> c_int {
    let ierr: c_int;
    let mut c_input: Vec<c_char>;
    let n: c_int;
    let mut i: c_int;

    n = Port_len_trim(input_file);
    // ALLOCATE without STAT= uses the same GNU Fortran error path as the
    // other translated allocations. Even a blank filename needs its NUL.
    c_input = Port_allocate(
        &[n.checked_add(1).unwrap_or_else(|| Port_size_overflow())],
        Port_allocate_at("openmx_api_f08.f90", 42),
    );
    i = 1;
    while i <= n {
        c_input[(i - 1) as usize] = input_file[(i - 1) as usize];
        i += 1;
    }
    c_input[(n + 1 - 1) as usize] = c_null_char;
    ierr = openmx_api_f_c(comm.MPI_VAL, c_input.as_ptr(), *nt);
    drop(c_input);
    ierr
}

/// # Safety
/// Arguments have the original GNU Fortran module ABI: live communicator and
/// integer references, CHARACTER bytes, and the trailing hidden length.
#[unsafe(export_name = "__openmx_api_f08_MOD_openmx_run")]
pub unsafe extern "C" fn Port_openmx_run(
    comm: *const MPI_Comm,
    input_file: *const c_char,
    nt: *const c_int,
    Port_input_file_len: usize,
) -> c_int {
    let Port_input_file = if Port_input_file_len == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(input_file, Port_input_file_len)
    };
    openmx_run(&*comm, Port_input_file, &*nt)
}
