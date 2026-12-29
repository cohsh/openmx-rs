//! The six original abc_col variants (source/abc_col-v1.c ... abc_col-v6.c),
//! separate analytic-Berry-connection programs that each link the original
//! reader (`abc_col-vN.o read_scfout.o`). Every variant keeps its original
//! functions and globals with their names and Rust module linkage; only the
//! read_scfout.h globals resolve to the reused reader's single C symbol owner.
//! The original stems contain `-`, so the files keep the original stem and the
//! modules use the registered names abc_col_v1 ... abc_col_v6.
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
    unreachable_code,
    clippy::all
)]

#[path = "abc_col-v1.rs"]
pub mod abc_col_v1;
#[path = "abc_col-v2.rs"]
pub mod abc_col_v2;
#[path = "abc_col-v3.rs"]
pub mod abc_col_v3;
#[path = "abc_col-v4.rs"]
pub mod abc_col_v4;
#[path = "abc_col-v5.rs"]
pub mod abc_col_v5;
#[path = "abc_col-v6.rs"]
pub mod abc_col_v6;
#[path = "../postprocess/read_scfout.rs"]
pub mod read_scfout;
