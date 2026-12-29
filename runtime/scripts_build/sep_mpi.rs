//! Port of `source/sep_mpi`, the shell driver that rewrites `MPI_Finalize` to
//! `MPI_Finalize()` in every `*.c`, `*.h` and `*.dat` file of the current
//! directory:
//!
//! ```text
//! ls *.c *.h *.dat > tmp_ls
//! ./sep_mpi.prl > tmp_command
//! chmod 777 tmp_command
//! ./tmp_command
//! ```
//!
//! The steps and their boundaries are described in `Port_tmp_command`.
#![allow(non_snake_case)]

pub fn Port_main() -> i32 {
    crate::Port_tmp_command::Port_driver(
        &[b"*.c", b"*.h", b"*.dat"],
        crate::Port_sep_mpi_prl::Port_run,
    )
}
