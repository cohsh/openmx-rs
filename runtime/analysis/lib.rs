//! Original OpenMX analysis targets polB, calB, Z2FH, esp, analysis_cwf_col and
//! analysis_cwf_noncol. polB, calB and Z2FH reuse the original-name reader
//! (`read_scfout.o` in the original link); esp reuses the original input tools
//! (`Inputtools.o`). Each executable's own original globals and functions keep
//! their names with Rust module linkage, separate from the SCF program.
//!
//! # Safety
//! Entries require the original valid inputs, live allocations and MPI state.
//! Original allocation requests and non-reentrant global ownership are retained.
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
    unused_macros,
    clippy::all
)]

#[path = "../source/program/Inputtools.rs"]
pub mod Inputtools;
pub mod Z2FH;
pub mod analysis_cwf_col;
pub mod analysis_cwf_noncol;
pub mod calB;
pub mod esp;
pub mod mimic_read_scfout;
pub mod polB;
#[path = "../postprocess/read_scfout.rs"]
pub mod read_scfout;
