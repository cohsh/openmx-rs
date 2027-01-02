// Original source: source/Hamiltonian_NC_Hs2.c (not built by the original makefile).
// /**********************************************************************
//   Hamiltonian_NC_Hs2.c:
//
//      Hamiltonian_NC_Hs2.c is a subroutine to make an Hamiltonian matrix
//      for non-collinear cluster and band calculation, which is distributed
//      over MPI cores according to data distribution of ScaLAPACK.
//
//   Log of Hamiltonian_NC_Hs2.c:
//
//      03/Feb./2019  Released by T. Ozaki
//
//     rule for the transformation of indices
//
//     **** il, jl (na_rows x na_cols) -> ig, jg (n x n)
//
//     ig = np_rows*nblk*((il)/nblk) + (il)%nblk + ((np_rows+my_prow)%np_rows)*nblk + 1;
//     jg = np_cols*nblk*((jl)/nblk) + (jl)%nblk + ((np_cols+my_pcol)%np_cols)*nblk + 1;
//
//     **** ig, jg (n x n) -> il, jl (na_rows x na_cols)
//
//     brow = (ig-1)/nblk;
//     bcol = (jg-1)/nblk;
//     prow = brow%np_rows;
//     pcol = bcol%np_cols;
//
//     if (my_prow==prow && my_pcol==pcol){
//
//       il = (brow/np_rows+1)*nblk+1;
//       jl = (bcol/np_cols+1)*nblk+1;
//
//       if(((my_prow+np_rows)%np_rows) >= (brow%np_rows)){
//
//         if(my_prow==prow){
//           il = il+(ig-1)%nblk;
//         }
//         il = il-nblk;
//       }
//
//       if(((my_pcol+np_cols)%np_cols) >= (bcol%np_cols)){
//
//         if(my_pcol==pcol){
//           jl = jl+(jg-1)%nblk;
//         }
//         jl = jl-nblk;
//       }
//     }
//     else{
//
//       il = -1;
//       jl = -1;
//     }
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
pub use super::Hamiltonian_Cluster_NC_Hs2::*;

#[cfg_attr(
    feature = "port-test-probes",
    export_name = "Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2"
)]
pub unsafe extern "C" fn Hamiltonian_NC_Hs2(
    rHs11: *mut f64,
    rHs22: *mut f64,
    rHs12: *mut f64,
    iHs11: *mut f64,
    iHs22: *mut f64,
    iHs12: *mut f64,
    Hs2: *mut dcomplex,
) {
    super::Hamiltonian_Cluster_NC_Hs2::Port_matrix::exchange(
        super::Hamiltonian_Cluster_NC_Hs2::Port_matrix::Blocks::Cluster {
            real: [rHs11, rHs22, rHs12],
            imag: [iHs11, iHs22, iHs12],
        },
        Hs2,
        None,
        false,
    )
}

#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    pub use super::Hamiltonian_NC_Hs2 as Port_Hamiltonian_NC_Hs2_Hamiltonian_NC_Hs2;
}
