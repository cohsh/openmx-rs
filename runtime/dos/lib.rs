//! Original DosMain target and its original source-unit dependencies.
//!
//! Inputtools and malloc_multidimarray are the files of runtime/source, because the original links
//! one object of each into openmx and into the programs of this crate.
//!
//! # Safety
//! Entries retain the original argument, storage and alias requirements.
//! Mutable globals belong to this independent original program.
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

pub mod DosMain;
#[path = "../source/program/Inputtools.rs"]
pub mod Inputtools;
pub mod OpticalConductivityMain;
pub mod Tetrahedron_Blochl;
pub mod cohp;
#[path = "../source/program/malloc_multidimarray.rs"]
pub mod malloc_multidimarray;
