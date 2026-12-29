//! Original OpenMX jx target. The original reader and input tools are reused;
//! this executable has its own original global storage, separate from SCF.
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
    clippy::all
)]

#[path = "../source/program/Inputtools.rs"]
pub mod Inputtools;
pub mod jx;
pub mod jx_LNO;
pub mod jx_band_indiv;
pub mod jx_band_psum;
pub mod jx_cluster;
pub mod jx_config;
pub mod jx_quicksort;
pub mod jx_tools;
pub mod jx_total_mem;
#[path = "../postprocess/read_scfout.rs"]
pub mod read_scfout;
