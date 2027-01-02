// Original source: source/Overlap_Cluster_Ss.c.
// /**********************************************************************
//   Overlap_Cluster_Ss.c:
//
//      Overlap_Cluster_Ss.c is a subroutine to make an overlap matrix
//      for cluster or molecular systems, which is distributed over MPI cores
//      according to data distribution of ScaLAPACK.
//
//   Log of Overlap_Cluster_Ss.c:
//
//      19/Nov/2018  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
pub use super::Hamiltonian_Cluster_Hs::*;

#[no_mangle]
pub unsafe extern "C" fn Overlap_Cluster_Ss(
    OLP0: *mut *mut *mut *mut f64,
    Ss: *mut f64,
    MP: *mut ::core::ffi::c_int,
    myworld1: ::core::ffi::c_int,
) {
    super::Hamiltonian_Cluster_Hs::Hamiltonian_Cluster_Hs(OLP0, Ss, MP, myworld1, myworld1)
}
