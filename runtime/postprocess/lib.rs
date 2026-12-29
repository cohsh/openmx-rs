//! Original OpenMX postprocessing source units. Their globals belong to this
//! separate original target, not to the running SCF program's globals.
//!
//! # Safety
//! Original entries require initialized live storage, original legal aliases,
//! valid input files/arguments, and live MPI where reached. Globals have their
//! original non-reentrant ownership. No implicit payload initialization is added.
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

pub mod add_gcube;
pub mod analysis_example;
pub mod bandgnu13;
pub mod bin2txt;
pub mod cif2omx;
pub mod cube2xsf;
pub mod diff_gcube;
pub mod diff_geo;
pub mod example_cif2omx;
pub mod expao;
pub mod frac2xyz;
pub mod gcube2oned;
pub mod gen_defile;
pub mod intensity_map;
pub mod iprod_gcube;
pub mod md2axsf;
pub mod mpao;
pub mod pdb2pao;
pub mod read_scfout;
pub mod spectra;
pub mod tp;
pub mod unit2xyz;
pub mod zero_fermi;

/// Original `DFT_DATA19/PAO/` directory of the distinct `DFT_DATA19/PAO/mpao.c`
/// source; its `mpao` module keeps that original path stem beside `source/mpao.c`.
pub mod DFT_DATA19 {
    pub mod PAO {
        pub mod mpao;
    }
}
