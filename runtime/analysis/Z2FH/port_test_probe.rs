//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to original Z2FH functions that no original main reaches. The
//! original functions, their visibility and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use super::dcomplex;
use ::core::ffi::{c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_Z2FH_Eigen_HH(
    Port_ac: *mut *mut dcomplex,
    Port_ko: *mut c_double,
    Port_n: c_int,
    Port_EVmax: c_int,
) {
    unsafe { super::Eigen_HH(Port_ac, Port_ko, Port_n, Port_EVmax) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_Z2FH_LU_fact(Port_n: c_int, Port_a: *mut *mut dcomplex) {
    unsafe { super::LU_fact(Port_n, Port_a) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_Z2FH_Cdiv(Port_a: dcomplex, Port_b: dcomplex) -> dcomplex {
    unsafe { super::Cdiv(Port_a, Port_b) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_Z2FH_Hamiltonian_Band(
    Port_RH: *mut *mut *mut *mut c_double,
    Port_H: *mut *mut dcomplex,
    Port_MP: *mut c_int,
    Port_k1: c_double,
    Port_k2: c_double,
    Port_k3: c_double,
) {
    unsafe { super::Hamiltonian_Band(Port_RH, Port_H, Port_MP, Port_k1, Port_k2, Port_k3) }
}
