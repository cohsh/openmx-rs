//! Original OpenMX standalone variant tools: 1d_periodic_well, check_lead,
//! BentNT, chi_symmetry, rot, find_Emin, find_Emin0, find_Emin2,
//! find_Emin_withS and dc, plus TRAN_Read (no original executable reaches it:
//! the makefile target MAIN_TRAN_Display_Gridvalue names a main source that
//! the fixed tree does not ship). check_lead and dc reuse the original input
//! tools (`Inputtools.o` in the original link) and dc the original-name reader
//! (`read_scfout.o`). Each executable's own original globals and functions keep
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

pub mod BentNT;
#[path = "../source/program/Inputtools.rs"]
pub mod Inputtools;
/// Original `source/1d_periodic_well.c`; its stem is not a Rust identifier, so
/// the file keeps the original stem and this module name carries the Port_ prefix.
#[path = "1d_periodic_well.rs"]
pub mod Port_1d_periodic_well;
pub mod TRAN_Read;
pub mod check_lead;
pub mod chi_symmetry;
pub mod dc;
pub mod find_Emin;
pub mod find_Emin0;
pub mod find_Emin2;
pub mod find_Emin_withS;
#[path = "../postprocess/read_scfout.rs"]
pub mod read_scfout;
pub mod rot;
