//! Test-only observer of the actual original-name ELPA parameters.
#![allow(non_snake_case)]

#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

/// The observer; the first argument is the profile index.
unsafe fn Port_main(Port_argc: i32, Port_argv: *mut *mut core::ffi::c_char) -> i32 {
    assert!(Port_argc > 1, "profile");
    let Port_argument = unsafe { core::ffi::CStr::from_ptr(*Port_argv.add(1)) };
    let Port_profile: usize = Port_argument
        .to_str()
        .expect("profile index")
        .parse()
        .expect("profile index");
    for (Port_name, Port_bits) in
        openmx_source::elpa2018::precision_kinds::Port_test_probe::Port_values(Port_profile)
    {
        println!("{} {:016X}", Port_name, Port_bits);
    }
    0
}

fn main() {
    unsafe { Port_utility_main::Port_run(Port_main) }
}
