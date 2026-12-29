#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // Link line of the original jx (source/makefile:891, `$(CC) $(OBJ_jx) $(LIB) -lm`): MPI,
    // LAPACK and BLAS. port_system_boundary stays unset, so Inputtools calls the C library.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_m],
        Port_check_cfg: &["port_system_boundary"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
