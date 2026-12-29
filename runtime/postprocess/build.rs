#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // analysis_example calls MPI, itself and through read_scfout (source/makefile:914, `$(LIB)`),
    // and zero_fermi calls LAPACK (dsygv_). The other programs of this crate call the C library
    // and libm only; the original builds ten of them with `gcc X.c -lm`
    // (source/makefile:1255-1273) and names `$(LIB)` for tp, which needs nothing from it.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_m],
        Port_check_cfg: &["xt3"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
