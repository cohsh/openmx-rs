//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original find_Emin2.c function that no original main reaches (rnd).
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use ::core::ffi::c_double;

#[no_mangle]
pub unsafe extern "C" fn port_test_find_Emin2_rnd(Port_width: c_double) -> c_double {
    unsafe { super::rnd(Port_width) }
}
