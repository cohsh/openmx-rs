#![allow(non_snake_case)]
#[path = "../Port_link.rs"]
mod Port_link;
use Port_link::Port_library::*;

fn main() {
    // External LAPACK/BLAS (zheevx_, zhegvx_, dsyevx_, dsygvx_, zgesvd_, zgetrf_, zgetri_, zgemm_) and
    // the GCC OpenMP runtime (omp_get_wtime of dtime in v5/v6) of the original -fopenmp build.
    Port_link::Port_link(&Port_link::Port_profile {
        Port_libraries: &[Port_MPI, Port_LAPACK, Port_OpenMP, Port_m],
        ..Port_link::PORT_PROFILE_NONE
    });
}
