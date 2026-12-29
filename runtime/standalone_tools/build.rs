#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // External LAPACK/BLAS (zheevx_, zhegvx_, zgemm_, dgetrf_, dgetri_) and the
    // GCC OpenMP runtime (omp_get_wtime of dc's dtime) of the original -fopenmp build.
    // port_system_boundary stays unset, so Inputtools calls the C library.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_OpenMP, Port_m],
        Port_check_cfg: &["port_system_boundary"],
        ..Port_link::PORT_PROFILE_NONE
    });
}
