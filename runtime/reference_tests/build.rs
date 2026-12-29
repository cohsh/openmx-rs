#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // External libraries of the original link line: PBLAS/BLACS, BLAS and
    // the GCC OpenMP runtime of the original -fopenmp build.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_ScaLAPACK, Port_OpenMP, Port_m],
        ..Port_link::PORT_PROFILE_NONE
    });
}
