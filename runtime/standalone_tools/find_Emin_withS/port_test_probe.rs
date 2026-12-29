//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original find_Emin_withS.c functions: rnd, which no original
//! main reaches, and find_Emin, whose only original call reads matrix elements
//! that main never initializes; the observer gives it fully initialized matrices.
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use ::core::ffi::{c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_find_Emin_withS_rnd(Port_width: c_double) -> c_double {
    unsafe { super::rnd(Port_width) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_find_Emin_withS_find_Emin(
    Port_n: c_int,
    Port_a: *mut *mut c_double,
    Port_s: *mut *mut c_double,
) -> c_double {
    unsafe { super::find_Emin(Port_n, Port_a, Port_s) }
}
