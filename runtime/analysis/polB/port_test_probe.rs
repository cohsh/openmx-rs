//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to original polB functions that no original main reaches. The
//! original functions, their visibility and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use super::dcomplex;
use ::core::ffi::{c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_polB_Eigen_HH(
    Port_ac: *mut *mut dcomplex,
    Port_ko: *mut c_double,
    Port_n: c_int,
    Port_EVmax: c_int,
) {
    unsafe { super::Eigen_HH(Port_ac, Port_ko, Port_n, Port_EVmax) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_polB_LU_fact(Port_n: c_int, Port_a: *mut *mut dcomplex) {
    unsafe { super::LU_fact(Port_n, Port_a) }
}
