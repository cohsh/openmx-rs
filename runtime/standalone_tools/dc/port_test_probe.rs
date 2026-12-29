//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original dc.c functions that no original main reaches
//! (Calc_Scissor_Matrix, Calc_r_VNL_Matrix, Csub, sgn, find_index with
//! generate_combinations/init_independent_components/map_to_independent, test)
//! and to the reached functions that prepare their original state.
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use super::{dcomplex, CGlobals};
use ::core::ffi::{c_char, c_double, c_int};

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_allocate_free_arrays(Port_mode: *mut c_char) {
    unsafe { super::allocate_free_arrays(Port_mode) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_Calc_Hk_Sk(
    Port_Hk: *mut dcomplex,
    Port_Sk: *mut dcomplex,
    Port_spin: c_int,
    Port_k1: c_double,
    Port_k2: c_double,
    Port_k3: c_double,
) {
    unsafe { super::Calc_Hk_Sk(Port_Hk, Port_Sk, Port_spin, Port_k1, Port_k2, Port_k3) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_lapack_zhegvx(
    Port_N: c_int,
    Port_A: *mut dcomplex,
    Port_B: *mut dcomplex,
    Port_Z: *mut dcomplex,
    Port_W: *mut c_double,
) {
    unsafe { super::lapack_zhegvx(Port_N, Port_A, Port_B, Port_Z, Port_W) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_Calc_Scissor_Matrix(
    Port_spin: c_int,
    Port_k1: c_double,
    Port_k2: c_double,
    Port_k3: c_double,
    Port_scissor: c_double,
    Port_WF: *mut dcomplex,
    Port_SCI: *mut *mut dcomplex,
) {
    unsafe {
        super::Calc_Scissor_Matrix(
            Port_spin,
            Port_k1,
            Port_k2,
            Port_k3,
            Port_scissor,
            Port_WF,
            Port_SCI,
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_Calc_r_VNL_Matrix(
    Port_spin: c_int,
    Port_k1: c_double,
    Port_k2: c_double,
    Port_k3: c_double,
    Port_WF: *mut dcomplex,
    Port_SCI: *mut *mut dcomplex,
    Port_r_VNL: *mut *mut dcomplex,
) {
    unsafe {
        super::Calc_r_VNL_Matrix(
            Port_spin, Port_k1, Port_k2, Port_k3, Port_WF, Port_SCI, Port_r_VNL,
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_Csub(Port_a: dcomplex, Port_b: dcomplex) -> dcomplex {
    unsafe { super::Csub(Port_a, Port_b) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_sgn(Port_nu: c_double) -> c_double {
    unsafe { super::sgn(Port_nu) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_find_index(
    Port_p: c_int,
    Port_list: *mut c_int,
    Port_xyz: c_int,
    Port_independent_list: *mut *mut *mut c_int,
    Port_independent_count: *mut c_int,
) -> c_int {
    unsafe {
        super::find_index(
            Port_p,
            Port_list,
            Port_xyz,
            Port_independent_list,
            Port_independent_count,
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_test() -> c_int {
    unsafe { super::test() }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_generate_combinations(
    Port_p: c_int,
    Port_start: c_int,
    Port_depth: c_int,
    Port_current: *mut c_int,
    Port_combo_list: *mut *mut *mut c_int,
    Port_combo_count: *mut c_int,
) {
    unsafe {
        super::generate_combinations(
            Port_p,
            Port_start,
            Port_depth,
            Port_current,
            Port_combo_list,
            Port_combo_count,
        )
    }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_init_independent_components(
    Port_p: c_int,
    Port_out_list: *mut *mut *mut c_int,
    Port_out_count: *mut c_int,
) {
    unsafe { super::init_independent_components(Port_p, Port_out_list, Port_out_count) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_map_to_independent(
    Port_p: c_int,
    Port_idx: *const c_int,
    Port_ind_list: *mut *mut c_int,
    Port_ind_count: c_int,
) -> c_int {
    unsafe { super::map_to_independent(Port_p, Port_idx, Port_ind_list, Port_ind_count) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_dc_MatDim() -> *mut c_int {
    &raw mut CGlobals::MatDim
}
