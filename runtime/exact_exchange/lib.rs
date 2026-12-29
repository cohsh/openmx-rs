//! Original OpenMX exact-exchange standalone programs: ker_cp_decomp,
//! ker_cp_decomp2 and ker_cp_decomp3 (CP decomposition trials of the
//! reciprocal Coulomb kernel) and lebedev_euler_xyz (Lebedev grid
//! conversion). The original makefile builds none of them. Each module keeps
//! its original source unit, function, variable and constant names; every
//! program is an independent executable with its own original storage.
//!
//! # Safety
//! Entries require the original defined inputs (argv, files) and live
//! allocations. Original allocation requests and indeterminate values are
//! retained. The caller must provide valid inputs.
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

pub mod ker_cp_decomp;
pub mod ker_cp_decomp2;
pub mod ker_cp_decomp3;
pub mod lebedev_euler_xyz;
