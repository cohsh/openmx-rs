#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // Link lines of the original kSpin programs (source/makefile:1282-1378,
    // `$(CC) $^ $(LIB) -lm`): MPI, LAPACK and BLAS. SIGMAEK selects the C branches.
    // port_kspin_link selects the modules and observer symbols in the kSpin link set.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_m],
        Port_check_cfg: &["port_system_boundary"],
        Port_package_cfg: &[
            ("openmx-kspin", &[]),
            ("openmx-kspin-sigmaek", &["SIGMAEK", "port_kspin_link"]),
        ],
        ..Port_link::PORT_PROFILE_NONE
    });
}
