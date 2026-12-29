#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // The original links DosMain, cohp and OpticalConductivityMain without `$(LIB)`
    // (source/makefile:836,851,1036): they call the C library and libm only (no MPI).
    // port_system_boundary stays unset, so Inputtools and malloc_multidimarray call the C library.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_m],
        Port_check_cfg: &["port_system_boundary", "xt3"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
