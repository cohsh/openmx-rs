//! Optional test access (feature `port-test-probes`); absent from production builds.
//! Forward to the original chi_symmetry.c helpers so that they can be compared
//! on inputs other than the single fixed call of the original main.
//! The original functions, globals and bodies stay unchanged.
#![allow(clippy::missing_safety_doc)]
use ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn port_test_chi_symmetry_generate_combinations(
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
pub unsafe extern "C" fn port_test_chi_symmetry_init_independent_components(
    Port_p: c_int,
    Port_out_list: *mut *mut *mut c_int,
    Port_out_count: *mut c_int,
) {
    unsafe { super::init_independent_components(Port_p, Port_out_list, Port_out_count) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_chi_symmetry_equal_indices(
    Port_a: *const c_int,
    Port_b: *const c_int,
    Port_p: c_int,
) -> c_int {
    unsafe { super::equal_indices(Port_a, Port_b, Port_p) }
}

#[no_mangle]
pub unsafe extern "C" fn port_test_chi_symmetry_map_to_independent(
    Port_p: c_int,
    Port_idx: *const c_int,
    Port_ind_list: *mut *mut c_int,
    Port_ind_count: c_int,
) -> c_int {
    unsafe { super::map_to_independent(Port_p, Port_idx, Port_ind_list, Port_ind_count) }
}
