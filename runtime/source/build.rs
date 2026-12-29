#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // Link line of the original openmx (source/makefile:205, `$(CC) $(OBJS) $(LIB) -lm`): MPI,
    // FFTW3 (fftw_* of the program units), ScaLAPACK with LAPACK and BLAS, the Fortran 2008 MPI
    // bindings with libgfortran (example_openmx_api_f08) and the OpenMP runtime of -fopenmp.
    // noomp is the original preprocessor condition of dtime.c; no build sets it.
    // port_system_boundary: Inputtools and malloc_multidimarray, whose objects other original
    // executables link as well, call the port_* functions of native.rs only in this crate.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[
            Port_MPI,
            Port_FFTW3,
            Port_ScaLAPACK,
            Port_MPI_F08,
            Port_gfortran,
            Port_OpenMP,
            Port_m,
        ],
        Port_cfg: &["port_system_boundary"],
        Port_check_cfg: &["noomp"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
