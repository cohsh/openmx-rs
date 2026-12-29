#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // The original programs call the C library and libm only (no MPI).
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_m],
        ..Port_link::PORT_PROFILE_NONE
    });
}
