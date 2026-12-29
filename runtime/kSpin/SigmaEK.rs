// Original source: source/SigmaEK.c, compiled without -DSIGMAEK.

#![allow(clippy::missing_safety_doc)]
#[no_mangle]
#[link_section = ".text.BandDispersion"]
pub unsafe extern "C" fn BandDispersion() {}
#[no_mangle]
#[link_section = ".text.GridCalc"]
pub unsafe extern "C" fn GridCalc() {}
#[no_mangle]
#[link_section = ".text.FermiLoop"]
pub unsafe extern "C" fn FermiLoop() {}
#[no_mangle]
#[link_section = ".text.MulPOnly"]
pub unsafe extern "C" fn MulPOnly() {}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
