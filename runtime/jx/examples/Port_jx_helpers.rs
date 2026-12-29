//! Link the shared finite-input observer to the actual Rust jx helpers.
#![allow(non_snake_case)]
use openmx_jx::{jx_quicksort, jx_tools};

#[path = "../../Port_observer.rs"]
mod Port_observer;

unsafe extern "C" {
    fn Port_jx_helpers() -> core::ffi::c_int;
}

fn main() {
    Port_observer::Port_retain! {
        jx_tools::{
            matmul_dcomplex_lapack, matmul_double_lapack, k_inversion, Overlap_Band,
            Hamiltonian_Band, Eigen_lapack, EigenBand_lapack, matinv_double_lapack,
            matinv_dcplx_lapack, dtime, zero_cfrac, gen_eigval_herm, gen_eigval_herm_lapack,
            dcplx_basis_transformation,
        },
        jx_quicksort::{
            qsort_int1, qsort_int, qsort_int3, qsort_double, qsort_double_int, qsort_double_int2,
            qsort_double3, qsort_double3B, dlists_cmp, dlists_cmp2, ilists_cmp,
        },
    }
    std::process::exit(unsafe { Port_jx_helpers() });
}
