#![allow(non_snake_case)]
use core::ffi::{c_char, CStr};
use openmx_postprocess::{frac2xyz, unit2xyz};

#[path = "coordinate/Port_coordinate_observer.rs"]
mod Port_coordinate_observer;
#[path = "../../../src/Port_utility_main.rs"]
mod Port_utility_main;

/// Select the Rust source unit without exporting its common helper names.
unsafe fn Port_main(Port_argc: i32, Port_argv: *mut *mut c_char) -> i32 {
    assert!(
        Port_argc > 1,
        "the first argument names the original source unit"
    );
    let Port_unit = unsafe { CStr::from_ptr(*Port_argv.add(1)) };
    macro_rules! Port_observe {
        ($Port_module:ident) => {
            Port_coordinate_observer::Port_coordinate_observe(
                $Port_module::ATV,
                $Port_module::fnjoint,
                $Port_module::chcp,
                $Port_module::sgn,
            )
        };
    }
    unsafe {
        match Port_unit.to_bytes() {
            b"frac2xyz" => Port_observe!(frac2xyz),
            b"unit2xyz" => Port_observe!(unit2xyz),
            _ => panic!("unknown original source unit"),
        }
    }
}

fn main() {
    unsafe { Port_utility_main::Port_run(Port_main) }
}
