//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original esp functions that no original main reaches
//! (SEQ, Species2int, read_vna) and expose the original globals they use.
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use super::CGlobals;
use ::core::ffi::{c_char, c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_esp_SEQ(
    Port_str1: *mut c_char,
    Port_str2: *mut c_char,
) -> c_int {
    unsafe { super::SEQ(Port_str1, Port_str2) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_esp_Species2int(Port_Species: *mut c_char) -> c_int {
    unsafe { super::Species2int(Port_Species) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_esp_read_vhart(Port_file: *mut c_char) {
    unsafe { super::read_vhart(Port_file) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_esp_read_vna(Port_file: *mut c_char) {
    unsafe { super::read_vna(Port_file) }
}

macro_rules! port_test_esp_global {
    ($Port_name:ident, $Port_type:ty, $Port_global:ident) => {
        #[no_mangle]
        pub unsafe extern "C" fn $Port_name() -> *mut $Port_type {
            &raw mut CGlobals::$Port_global
        }
    };
}
port_test_esp_global!(port_test_esp_SpeciesNum, c_int, SpeciesNum);
port_test_esp_global!(port_test_esp_SpeName, *mut *mut c_char, SpeName);
port_test_esp_global!(port_test_esp_atomnum, c_int, atomnum);
port_test_esp_global!(port_test_esp_Grid_Origin, [c_double; 4], Grid_Origin);
port_test_esp_global!(port_test_esp_gtv, [[c_double; 4]; 4], gtv);
port_test_esp_global!(port_test_esp_Ngrid1, c_int, Ngrid1);
port_test_esp_global!(port_test_esp_Ngrid2, c_int, Ngrid2);
port_test_esp_global!(port_test_esp_Ngrid3, c_int, Ngrid3);
port_test_esp_global!(port_test_esp_WhatSpecies, *mut c_int, WhatSpecies);
port_test_esp_global!(port_test_esp_Gxyz, *mut *mut c_double, Gxyz);
port_test_esp_global!(port_test_esp_VNA, *mut *mut *mut c_double, VNA);
