//! Link the shared ELPA-helper driver (tests/Port_reference_tests_elpa_helpers.c)
//! to the Rust get_elpa_row_col_comms and simple_template_real ports.
#![allow(non_snake_case)]

#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

unsafe extern "C" {
    fn Port_reference_tests_elpa_helpers(
        argc: core::ffi::c_int,
        argv: *mut *mut core::ffi::c_char,
    ) -> core::ffi::c_int;
}

/// The external Fortran entry an includer of the assumed-size template would
/// provide (arguments by address); the driver calls it like the original.
#[unsafe(export_name = "double_hh_trafo_real_generic_simple_double_")]
unsafe extern "C" fn Port_double_hh_trafo_real_generic_simple_double(
    q: *mut f64,
    hh: *const f64,
    nb: *const i32,
    nq: *const i32,
    ldq: *const i32,
    ldh: *const i32,
) {
    unsafe {
        openmx_source::elpa2018::simple_template_real::double_hh_trafo_real_generic_simple_double(
            q, hh, *nb, *nq, *ldq, *ldh,
        )
    }
}

fn main() {
    std::hint::black_box(
        openmx_source::get_elpa_row_col_comms::Port_get_elpa_row_col_comms as *const (),
    );
    // The driver is the entry of the shared process boundary.
    unsafe {
        Port_utility_main::Port_run(|Port_argc, Port_argv| {
            Port_reference_tests_elpa_helpers(Port_argc, Port_argv)
        })
    }
}
