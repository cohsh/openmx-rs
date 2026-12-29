//! Link the shared Timetool driver (tests/Port_reference_tests_Timetool.c) to
//! the actual Rust Timetool unit and its original external Timetool_times.
#![allow(non_snake_case)]

unsafe extern "C" {
    fn Port_reference_tests_Timetool() -> core::ffi::c_int;
}

fn main() {
    // Retain the original external entry referenced by the separately linked driver.
    std::hint::black_box(openmx_reference_tests::Timetool::Timetool_times as *const ());
    std::process::exit(unsafe { Port_reference_tests_Timetool() });
}
