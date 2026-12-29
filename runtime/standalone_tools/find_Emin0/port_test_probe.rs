//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original find_Emin0.c find_Emin, whose iteration limit the
//! fixed main never reaches; the observer gives it a slowly converging matrix.
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use ::core::ffi::{c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_find_Emin0_find_Emin(
    Port_n: c_int,
    Port_a: *mut *mut c_double,
) -> c_double {
    unsafe { super::find_Emin(Port_n, Port_a) }
}
