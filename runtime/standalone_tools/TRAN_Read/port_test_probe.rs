//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original TRAN_Read.c readers, which no original executable
//! reaches (the makefile target MAIN_TRAN_Display_Gridvalue names a main source
//! absent from the fixed tree). The original functions and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use super::{dcomplex, FILE};
use ::core::ffi::{c_char, c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_TRAN_Read_TRAN_Read_double(
    Port_str: *mut c_char,
    Port_n1: c_int,
    Port_n2: c_int,
    Port_a: *mut c_double,
) {
    unsafe { super::TRAN_Read_double(Port_str, Port_n1, Port_n2, Port_a) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_TRAN_Read_TRAN_Read_dcomplex(
    Port_str: *mut c_char,
    Port_n1: c_int,
    Port_n2: c_int,
    Port_a: *mut dcomplex,
) {
    unsafe { super::TRAN_Read_dcomplex(Port_str, Port_n1, Port_n2, Port_a) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_TRAN_Read_TRAN_FRead2_binary_double(
    Port_fp: *mut FILE,
    Port_n1: c_int,
    Port_n2: c_int,
    Port_gc: *mut c_double,
) {
    unsafe { super::TRAN_FRead2_binary_double(Port_fp, Port_n1, Port_n2, Port_gc) }
}
