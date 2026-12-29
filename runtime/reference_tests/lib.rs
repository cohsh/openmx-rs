//! Original OpenMX test, benchmark and ELPA driver programs. Each module keeps
//! its original source unit, function, variable, constant and argument names;
//! every program is an independent executable with its own original global
//! storage. `Timetool` is the original timing library unit.
//!
//! # Safety
//! Entries require the original defined inputs, live allocations, and the
//! MPI/OpenMP state of the original program. Original allocation requests,
//! data races and non-reentrant global ownership are retained, not repaired.
#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_imports,
    unused_mut,
    unused_assignments,
    unused_variables,
    unused_labels,
    clippy::all
)]

pub mod Bench_MatMul;
pub mod Mio_tester;
pub mod Mio_tester2;
pub mod Timetool;
#[cfg(feature = "port-elpa")]
pub mod elpa_col;
#[cfg(feature = "port-elpa")]
pub mod elpa_noncol;
pub mod io_tester;
pub mod mpi_multi_world;
pub mod mpi_multi_world2;
pub mod mpi_non_blocking;
pub mod rmmpi;
pub mod test_cp;
pub mod test_mpi;
pub mod test_mpi2;
pub mod test_mpi3;
pub mod test_mpi4;
pub mod test_openmp;
pub mod test_openmp2;
pub mod test_openmp3;
pub mod test_pdgemm;
pub mod test_pdgemm2;

// The ELPA drivers call the bundled ELPA port through its original external
// Fortran entries (`solve_evp_complex_`, `elpa_solve_evp_complex_2stage_double_impl_`).
#[cfg(feature = "port-elpa")]
extern crate openmx_source;

// Rust-only libgomp boundary shared with the OpenMX source port.
#[path = "../source/port_openmp.rs"]
pub mod port_openmp;
