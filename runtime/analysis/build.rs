#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // Link lines of the original esp, polB, calB, Z2FH and analysis_cwf programs
    // (source/makefile:930-1075, `$(CC) ... $(LIB) -lm`): MPI, LAPACK and BLAS. HWF and SOField
    // are the original preprocessor conditions of mimic_read_scfout.h (inactive by default).
    // port_system_boundary stays unset, so Inputtools calls the C library.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_m],
        Port_check_cfg: &["HWF", "SOField", "port_system_boundary"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
