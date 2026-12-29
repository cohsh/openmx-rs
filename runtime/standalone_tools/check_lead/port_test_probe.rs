//! Optional test access (feature `port-test-probes`); absent from production builds.
//! check_lead.c reads DFT_DATA_PATH but neither declares nor assigns it (the
//! openmx_common.h declaration taken for both builds is all zero), so the
//! original main only reaches /PAO/. The observer stores a data path in that
//! original global and then calls the unchanged original main.
#![allow(clippy::missing_safety_doc)]
use super::CGlobals;
use ::core::ffi::{c_char, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_check_lead_DFT_DATA_PATH() -> *mut c_char {
    (&raw mut CGlobals::DFT_DATA_PATH).cast()
}

#[no_mangle]
pub unsafe extern "C" fn port_test_check_lead_main(
    Port_argc: c_int,
    Port_argv: *mut *mut c_char,
) -> c_int {
    unsafe { super::main(Port_argc, Port_argv) }
}
