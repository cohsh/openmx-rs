//! Original-name C-compatible Rust source entry points.
//!
//! # Raw-source safety contract
//! Every computational entry is unsafe. The caller exclusively coordinates
//! every reached source/global object and external update for the call lifetime.
//! Shared/read-only or disjoint accesses legal in the original source need not
//! be serialized. No exclusive ownership of untouched state is required.
//! Every actually reached source read is initialized and has live aligned
//! storage of the required extent; every store is writable. Only aliases legal
//! for the original reached access sequence are permitted. C integer/float
//! conversions and indices must stay in the original defined domain.
//! Strings and FILE objects remain live for all uses, including saved pointers.
//! Native C/Open MPI/GOMP/BLAS/LAPACK/BLACS ABI compatibility is required.
//! Where MPI is reached, MPI/handles remain live and calls obey its thread level.
//! Hybrid runs that create OpenMP workers require MPI_THREAD_FUNNELED or higher,
//! even when MPI calls occur only on the initiating/main thread. ELPA2 workers
//! require MPI_THREAD_MULTIPLE: their single regions can select any worker and
//! their MPI_Wtime calls can overlap. port_MPI_Init requests MULTIPLE; a host
//! that initializes MPI itself must provide it before entering those paths.
//! All ranks follow compatible original collective metadata/protocols.
//! GOMP workers may access only the original shared/private environment, finish
//! before the initiating call returns, and never unwind across the C boundary.
//! No safe computational wrapper, &mut-static getter, or implicit initializer
//! is provided. PortRawGlobals exposes raw addresses and proves no ownership.
//!
//! The crate has one configuration: every module below is always compiled and
//! native.rs supplies the port_* system connection. The feature names native
//! and program select nothing; they remain only for callers that still pass
//! them. source-variants adds the library variants, which nothing calls.
//! Unported callees terminate explicitly and are not successful
//! implementations.
//!
//! Computational calls remain unsafe:
//! ```compile_fail
//! openmx_source::FT_VNA::FT_VNA();
//! ```
//! The address getter does not create ownership or initialized payloads:
//! ```compile_fail
//! openmx_source::openmx_common::port_globals();
//! ```
#![allow(
    dead_code,
    non_snake_case,
    non_camel_case_types,
    non_upper_case_globals,
    unused_imports,
    unused_mut,
    unused_assignments,
    unused_variables,
    unused_labels
)]
pub mod elpa1;
pub mod elpa2018;
pub mod example_openmx_api_f08;
pub mod get_elpa_row_col_comms;
mod native;
pub mod openmx_api_f08;
mod port_binary80;
mod port_boundary;
mod port_complex;
mod port_elpa;
mod port_gfortran;
pub mod port_openmp;
pub mod port_openmp_next;
pub mod solve_evp_complex;
pub mod solve_evp_real;
// Preserve original C expression/branch/literal forms.
#[allow(
    clippy::wildcard_in_or_patterns,
    clippy::unnecessary_cast,
    clippy::if_same_then_else,
    clippy::ptr_offset_with_cast,
    clippy::collapsible_if,
    clippy::collapsible_match,
    clippy::neg_multiply,
    clippy::ifs_same_cond,
    clippy::manual_clamp,
    clippy::while_immutable_condition,
    clippy::single_match,
    clippy::eq_op,
    clippy::self_assignment,
    clippy::needless_return,
    clippy::excessive_precision,
    clippy::approx_constant,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::assign_op_pattern
)]
pub mod src {
    #[path = "../program/DFT.rs"]
    pub mod DFT;
    pub mod Dr_KumoF;
    pub mod Dr_RadialF;

    pub mod FT_NLP;
    pub mod FT_PAO;
    pub mod Gauss_Legendre;
    pub mod Nonlocal_RadialF;
    pub mod RadialF;

    #[path = "../program/ADIIS_Mixing_DM.rs"]
    pub mod ADIIS_Mixing_DM;
    #[path = "../program/Allocate_Arrays.rs"]
    pub mod Allocate_Arrays;
    #[path = "../program/Allocate_DM_for_LPQ.rs"]
    pub mod Allocate_DM_for_LPQ;
    #[path = "../program/AngularF.rs"]
    pub mod AngularF;
    #[path = "../program/Band_DFT_Col.rs"]
    pub mod Band_DFT_Col;
    #[path = "../program/Band_DFT_Col_CWF.rs"]
    pub mod Band_DFT_Col_CWF;
    #[path = "../program/Band_DFT_Col_DMmu.rs"]
    pub mod Band_DFT_Col_DMmu;
    #[path = "../program/Band_DFT_Col_Optical_ScaLAPACK.rs"]
    pub mod Band_DFT_Col_Optical_ScaLAPACK;
    #[path = "../program/Band_DFT_Dosout.rs"]
    pub mod Band_DFT_Dosout;
    #[path = "../program/Band_DFT_MO.rs"]
    pub mod Band_DFT_MO;
    #[path = "../program/Band_DFT_NonCol.rs"]
    pub mod Band_DFT_NonCol;
    #[path = "../program/Band_DFT_NonCol_CWF.rs"]
    pub mod Band_DFT_NonCol_CWF;
    #[path = "../program/Band_DFT_NonCol_DMmu.rs"]
    pub mod Band_DFT_NonCol_DMmu;
    #[path = "../program/Band_DFT_NonCol_GB.rs"]
    pub mod Band_DFT_NonCol_GB;
    #[path = "../program/Band_DFT_NonCol_Optical.rs"]
    pub mod Band_DFT_NonCol_Optical;
    #[path = "../program/Band_DFT_kpath.rs"]
    pub mod Band_DFT_kpath;
    #[path = "../program/Band_DFT_kpath_LNO.rs"]
    pub mod Band_DFT_kpath_LNO;
    #[path = "../program/BroadCast_ComplexMatrix.rs"]
    pub mod BroadCast_ComplexMatrix;
    #[path = "../program/BroadCast_ReMatrix.rs"]
    pub mod BroadCast_ReMatrix;
    #[path = "../program/CWF2W90.rs"]
    pub mod CWF2W90;
    #[path = "../program/Calc_LNAO.rs"]
    pub mod Calc_LNAO;
    #[path = "../program/Calc_LNBO.rs"]
    pub mod Calc_LNBO;
    #[path = "../program/Calc_OLPexp.rs"]
    pub mod Calc_OLPexp;
    #[path = "../program/Calc_optical.rs"]
    pub mod Calc_optical;
    #[path = "../program/Cluster_DFT_Col.rs"]
    pub mod Cluster_DFT_Col;
    #[path = "../program/Cluster_DFT_Col_CWF.rs"]
    pub mod Cluster_DFT_Col_CWF;
    #[path = "../program/Cluster_DFT_Col_DMmu.rs"]
    pub mod Cluster_DFT_Col_DMmu;
    #[path = "../program/Cluster_DFT_Col_LNO.rs"]
    pub mod Cluster_DFT_Col_LNO;
    #[path = "../program/Cluster_DFT_Dosout.rs"]
    pub mod Cluster_DFT_Dosout;
    #[path = "../program/Cluster_DFT_NonCol.rs"]
    pub mod Cluster_DFT_NonCol;
    #[path = "../program/Cluster_DFT_NonCol_CWF.rs"]
    pub mod Cluster_DFT_NonCol_CWF;
    #[path = "../program/Cluster_DFT_NonCol_DMmu.rs"]
    pub mod Cluster_DFT_NonCol_DMmu;
    #[path = "../program/Cluster_DFT_ON2.rs"]
    pub mod Cluster_DFT_ON2;
    #[path = "../program/Cluster_DFT_Optical.rs"]
    pub mod Cluster_DFT_Optical;
    #[path = "../program/Cluster_DFT_Optical_ScaLAPACK.rs"]
    pub mod Cluster_DFT_Optical_ScaLAPACK;
    #[path = "../program/Cont_Matrix0.rs"]
    pub mod Cont_Matrix0;
    #[path = "../program/Cont_Matrix1.rs"]
    pub mod Cont_Matrix1;
    #[path = "../program/Cont_Matrix2.rs"]
    pub mod Cont_Matrix2;
    #[path = "../program/Cont_Matrix3.rs"]
    pub mod Cont_Matrix3;
    #[path = "../program/Cont_Matrix4.rs"]
    pub mod Cont_Matrix4;
    #[path = "../program/Contract_Hamiltonian.rs"]
    pub mod Contract_Hamiltonian;
    #[path = "../program/Contract_iHNL.rs"]
    pub mod Contract_iHNL;
    #[path = "../program/Coulomb_Interaction.rs"]
    pub mod Coulomb_Interaction;
    #[path = "../program/Cutoff.rs"]
    pub mod Cutoff;
    #[path = "../program/DFTD3vdW_init.rs"]
    pub mod DFTD3vdW_init;
    #[path = "../program/DFTDvdW_init.rs"]
    pub mod DFTDvdW_init;
    #[path = "../program/DIIS_Mixing_DM.rs"]
    pub mod DIIS_Mixing_DM;
    #[path = "../program/DIIS_Mixing_Rhok.rs"]
    pub mod DIIS_Mixing_Rhok;
    #[path = "../program/Divide_Conquer.rs"]
    pub mod Divide_Conquer;
    #[path = "../program/Divide_Conquer_Dosout.rs"]
    pub mod Divide_Conquer_Dosout;
    #[path = "../program/Divide_Conquer_LNO.rs"]
    pub mod Divide_Conquer_LNO;
    #[path = "../program/Dr_VH_AtomF.rs"]
    pub mod Dr_VH_AtomF;
    #[path = "../program/Dr_VNAF.rs"]
    pub mod Dr_VNAF;
    #[path = "../program/EGAC_DFT.rs"]
    pub mod EGAC_DFT;
    #[path = "../program/Eff_Hub_Pot.rs"]
    pub mod Eff_Hub_Pot;
    #[path = "../program/EigenBand_lapack.rs"]
    pub mod EigenBand_lapack;
    #[path = "../program/Eigen_PHH.rs"]
    pub mod Eigen_PHH;
    #[path = "../program/Eigen_PReHH.rs"]
    pub mod Eigen_PReHH;
    #[path = "../program/Eigen_lapack.rs"]
    pub mod Eigen_lapack;
    #[path = "../program/Eigen_lapack2.rs"]
    pub mod Eigen_lapack2;
    #[path = "../program/Eigen_lapack3.rs"]
    pub mod Eigen_lapack3;
    #[path = "../program/Electric_Polarization_BandCol.rs"]
    pub mod Electric_Polarization_BandCol;
    #[path = "../program/Electric_Polarization_BandNonCol.rs"]
    pub mod Electric_Polarization_BandNonCol;
    #[path = "../program/EulerAngle_Spin.rs"]
    pub mod EulerAngle_Spin;
    // The reference cannot compile Expand_ReCoulomb_Kernel.c (undeclared names);
    // only the test feature compiles it, with those names as external objects.
    #[cfg(feature = "port-test-rec-coulomb")]
    #[path = "../program/Expand_ReCoulomb_Kernel.rs"]
    pub mod Expand_ReCoulomb_Kernel;
    #[path = "../program/FT_ProExpn_VNA.rs"]
    pub mod FT_ProExpn_VNA;
    #[path = "../program/FT_ProductPAO.rs"]
    pub mod FT_ProductPAO;
    pub mod FT_VNA;
    #[path = "../program/File_CntCoes.rs"]
    pub mod File_CntCoes;
    #[path = "../program/Find_CGrids.rs"]
    pub mod Find_CGrids;
    #[path = "../program/Force.rs"]
    pub mod Force;
    #[path = "../program/Force_test.rs"]
    pub mod Force_test;
    #[path = "../program/Free_Arrays.rs"]
    pub mod Free_Arrays;
    #[path = "../program/Fuzzy_Weight.rs"]
    pub mod Fuzzy_Weight;
    #[path = "../program/GR_Pulay_DM.rs"]
    pub mod GR_Pulay_DM;
    pub mod Gaunt;
    #[path = "../program/Generate_Wannier.rs"]
    pub mod Generate_Wannier;
    #[path = "../program/Generating_MP_Special_Kpt.rs"]
    pub mod Generating_MP_Special_Kpt;
    #[path = "../program/Get_Cnt_Orbitals.rs"]
    pub mod Get_Cnt_Orbitals;
    #[path = "../program/Get_Cnt_dOrbitals.rs"]
    pub mod Get_Cnt_dOrbitals;
    #[path = "../program/Get_OneD_HS_Col.rs"]
    pub mod Get_OneD_HS_Col;
    #[path = "../program/Get_Orbitals.rs"]
    pub mod Get_Orbitals;
    #[path = "../program/Get_dOrbitals.rs"]
    pub mod Get_dOrbitals;
    #[path = "../program/Hamiltonian_Band.rs"]
    pub mod Hamiltonian_Band;
    #[path = "../program/Hamiltonian_Band_NC.rs"]
    pub mod Hamiltonian_Band_NC;
    #[path = "../program/Hamiltonian_Band_NC_Hs2.rs"]
    pub mod Hamiltonian_Band_NC_Hs2;
    #[path = "../program/Hamiltonian_Cluster.rs"]
    pub mod Hamiltonian_Cluster;
    #[path = "../program/Hamiltonian_Cluster_Hs.rs"]
    pub mod Hamiltonian_Cluster_Hs;
    #[path = "../program/Hamiltonian_Cluster_NC.rs"]
    pub mod Hamiltonian_Cluster_NC;
    #[path = "../program/Hamiltonian_Cluster_NC_Hs2.rs"]
    pub mod Hamiltonian_Cluster_NC_Hs2;
    #[path = "../program/Hamiltonian_Cluster_SO.rs"]
    pub mod Hamiltonian_Cluster_SO;
    #[path = "../program/Init_List_YOUSO.rs"]
    pub mod Init_List_YOUSO;
    #[path = "../program/Initial_CntCoes.rs"]
    pub mod Initial_CntCoes;
    #[path = "../program/Initial_CntCoes2.rs"]
    pub mod Initial_CntCoes2;
    #[path = "../program/Input_std.rs"]
    pub mod Input_std;
    #[path = "../program/Inputtools.rs"]
    pub mod Inputtools;
    #[path = "../program/Kerker_Mixing_Rhok.rs"]
    pub mod Kerker_Mixing_Rhok;
    #[path = "../program/Krylov.rs"]
    pub mod Krylov;
    #[path = "../program/KumoF.rs"]
    pub mod KumoF;
    #[path = "../program/LNO.rs"]
    pub mod LNO;
    #[path = "../program/LU_inverse.rs"]
    pub mod LU_inverse;
    #[path = "../program/Lapack_LU_inverse.rs"]
    pub mod Lapack_LU_inverse;
    #[path = "../program/MD_pac.rs"]
    pub mod MD_pac;
    #[path = "../program/MTRAN_EigenChannel.rs"]
    pub mod MTRAN_EigenChannel;
    #[path = "../program/Make_Comm_Worlds.rs"]
    pub mod Make_Comm_Worlds;
    #[path = "../program/Make_FracCoord.rs"]
    pub mod Make_FracCoord;
    #[path = "../program/Make_InputFile_with_FinalCoord.rs"]
    pub mod Make_InputFile_with_FinalCoord;
    #[path = "../program/Maketest.rs"]
    pub mod Maketest;
    #[path = "../program/Matrix_Band_LNO.rs"]
    pub mod Matrix_Band_LNO;
    #[path = "../program/Memory_Leak_test.rs"]
    pub mod Memory_Leak_test;
    #[path = "../program/Merge_LogFile.rs"]
    pub mod Merge_LogFile;
    #[path = "../program/Mixing_DM.rs"]
    pub mod Mixing_DM;
    #[path = "../program/Mixing_H.rs"]
    pub mod Mixing_H;
    #[path = "../program/Mixing_V.rs"]
    pub mod Mixing_V;
    #[path = "../program/Mulliken_Charge.rs"]
    pub mod Mulliken_Charge;
    #[path = "../program/NBO_Cluster.rs"]
    pub mod NBO_Cluster;
    #[path = "../program/NBO_Krylov.rs"]
    pub mod NBO_Krylov;
    #[path = "../program/NabraMatrixElements.rs"]
    pub mod NabraMatrixElements;
    #[path = "../program/Nonlocal_Basis.rs"]
    pub mod Nonlocal_Basis;
    #[path = "../program/Occupation_Number_LDA_U.rs"]
    pub mod Occupation_Number_LDA_U;
    #[path = "../program/Opt_Contraction.rs"]
    pub mod Opt_Contraction;
    #[path = "../program/Orbital_Moment.rs"]
    pub mod Orbital_Moment;
    #[path = "../program/OutData.rs"]
    pub mod OutData;
    #[path = "../program/Output_CompTime.rs"]
    pub mod Output_CompTime;
    #[path = "../program/Output_Energy_Decomposition.rs"]
    pub mod Output_Energy_Decomposition;
    #[path = "../program/Overlap_Band.rs"]
    pub mod Overlap_Band;
    #[path = "../program/Overlap_Band_NC_Ss2.rs"]
    pub mod Overlap_Band_NC_Ss2;
    #[path = "../program/Overlap_Cluster.rs"]
    pub mod Overlap_Cluster;
    #[path = "../program/Overlap_Cluster_LNO_Ss.rs"]
    pub mod Overlap_Cluster_LNO_Ss;
    #[path = "../program/Overlap_Cluster_NC_Ss2.rs"]
    pub mod Overlap_Cluster_NC_Ss2;
    #[path = "../program/Overlap_Cluster_Ss.rs"]
    pub mod Overlap_Cluster_Ss;
    #[path = "../program/PhiF.rs"]
    pub mod PhiF;
    #[path = "../program/Poisson.rs"]
    pub mod Poisson;
    #[path = "../program/Poisson_ESM.rs"]
    pub mod Poisson_ESM;
    #[path = "../program/Population_Analysis_Wannier.rs"]
    pub mod Population_Analysis_Wannier;
    #[path = "../program/Population_Analysis_Wannier2.rs"]
    pub mod Population_Analysis_Wannier2;
    #[path = "../program/Pot_NeutralAtom.rs"]
    pub mod Pot_NeutralAtom;
    pub mod PrintMemory;
    #[path = "../program/PrintMemory_Fix.rs"]
    pub mod PrintMemory_Fix;
    #[path = "../program/QuickSort.rs"]
    pub mod QuickSort;
    pub mod RF_BesselF;
    #[path = "../program/ReLU_inverse.rs"]
    pub mod ReLU_inverse;
    #[path = "../program/RestartFileDFT.rs"]
    pub mod RestartFileDFT;
    #[path = "../program/Runtest.rs"]
    pub mod Runtest;
    #[path = "../program/SCF2File.rs"]
    pub mod SCF2File;
    #[path = "../program/SetPara_DFT.rs"]
    pub mod SetPara_DFT;
    #[path = "../program/Set_Aden_Grid.rs"]
    pub mod Set_Aden_Grid;
    #[path = "../program/Set_Allocate_Atom2CPU.rs"]
    pub mod Set_Allocate_Atom2CPU;
    #[path = "../program/Set_ContMat_Cluster_LNO.rs"]
    pub mod Set_ContMat_Cluster_LNO;
    #[path = "../program/Set_CoreHoleMatrix.rs"]
    pub mod Set_CoreHoleMatrix;
    #[path = "../program/Set_Density_Grid.rs"]
    pub mod Set_Density_Grid;
    #[path = "../program/Set_Hamiltonian.rs"]
    pub mod Set_Hamiltonian;
    #[path = "../program/Set_Initial_DM.rs"]
    pub mod Set_Initial_DM;
    #[path = "../program/Set_Nonlocal.rs"]
    pub mod Set_Nonlocal;
    pub mod Set_OLP_Kin;
    #[path = "../program/Set_OLP_p.rs"]
    pub mod Set_OLP_p;
    #[path = "../program/Set_Orbitals_Grid.rs"]
    pub mod Set_Orbitals_Grid;
    #[path = "../program/Set_ProExpn_VNA.rs"]
    pub mod Set_ProExpn_VNA;
    #[path = "../program/Set_Vpot.rs"]
    pub mod Set_Vpot;
    #[path = "../program/Set_XC_Grid.rs"]
    pub mod Set_XC_Grid;
    #[path = "../program/Set_XMCD_penalty.rs"]
    pub mod Set_XMCD_penalty;
    #[path = "../program/Set_dOrbitals_Grid.rs"]
    pub mod Set_dOrbitals_Grid;
    #[path = "../program/Show_DFT_DATA.rs"]
    pub mod Show_DFT_DATA;
    #[path = "../program/Simple_Mixing_DM.rs"]
    pub mod Simple_Mixing_DM;
    #[path = "../program/Smoothing_Func.rs"]
    pub mod Smoothing_Func;
    pub mod Spherical_Bessel;
    #[path = "../program/Stress.rs"]
    pub mod Stress;
    #[path = "../program/Stress_test.rs"]
    pub mod Stress_test;
    #[path = "../program/TRAN_Add_ADensity_Lead.rs"]
    pub mod TRAN_Add_ADensity_Lead;
    #[path = "../program/TRAN_Add_Density_Lead.rs"]
    pub mod TRAN_Add_Density_Lead;
    #[path = "../program/TRAN_Allocate.rs"]
    pub mod TRAN_Allocate;
    #[path = "../program/TRAN_Allocate_NC.rs"]
    pub mod TRAN_Allocate_NC;
    #[path = "../program/TRAN_Apply_Bias2e.rs"]
    pub mod TRAN_Apply_Bias2e;
    #[path = "../program/TRAN_CDen_Main.rs"]
    pub mod TRAN_CDen_Main;
    #[path = "../program/TRAN_Calc_CentGreen.rs"]
    pub mod TRAN_Calc_CentGreen;
    #[path = "../program/TRAN_Calc_CentGreenLesser.rs"]
    pub mod TRAN_Calc_CentGreenLesser;
    #[path = "../program/TRAN_Calc_CurrentDensity.rs"]
    pub mod TRAN_Calc_CurrentDensity;
    #[path = "../program/TRAN_Calc_GridBound.rs"]
    pub mod TRAN_Calc_GridBound;
    #[path = "../program/TRAN_Calc_Hopping_G.rs"]
    pub mod TRAN_Calc_Hopping_G;
    #[path = "../program/TRAN_Calc_OneTransmission.rs"]
    pub mod TRAN_Calc_OneTransmission;
    #[path = "../program/TRAN_Calc_SelfEnergy.rs"]
    pub mod TRAN_Calc_SelfEnergy;
    #[path = "../program/TRAN_Calc_SurfGreen.rs"]
    pub mod TRAN_Calc_SurfGreen;
    #[path = "../program/TRAN_Channel_Functions.rs"]
    pub mod TRAN_Channel_Functions;
    #[path = "../program/TRAN_Channel_Output.rs"]
    pub mod TRAN_Channel_Output;
    #[path = "../program/TRAN_Check_Input.rs"]
    pub mod TRAN_Check_Input;
    #[path = "../program/TRAN_Check_Region.rs"]
    pub mod TRAN_Check_Region;
    #[path = "../program/TRAN_Check_Region_Lead.rs"]
    pub mod TRAN_Check_Region_Lead;
    #[path = "../program/TRAN_Credit.rs"]
    pub mod TRAN_Credit;
    #[path = "../program/TRAN_DFT.rs"]
    pub mod TRAN_DFT;
    #[path = "../program/TRAN_DFT_Dosout.rs"]
    pub mod TRAN_DFT_Dosout;
    #[path = "../program/TRAN_DFT_NC.rs"]
    pub mod TRAN_DFT_NC;
    #[path = "../program/TRAN_Deallocate_Electrode_Grid.rs"]
    pub mod TRAN_Deallocate_Electrode_Grid;
    #[path = "../program/TRAN_Deallocate_RestartFile.rs"]
    pub mod TRAN_Deallocate_RestartFile;
    #[path = "../program/TRAN_Distribute_Node.rs"]
    pub mod TRAN_Distribute_Node;
    #[path = "../program/TRAN_Input_std.rs"]
    pub mod TRAN_Input_std;
    #[path = "../program/TRAN_Input_std_Atoms.rs"]
    pub mod TRAN_Input_std_Atoms;
    #[path = "../program/TRAN_Main_Analysis.rs"]
    pub mod TRAN_Main_Analysis;
    #[path = "../program/TRAN_Main_Analysis_NC.rs"]
    pub mod TRAN_Main_Analysis_NC;
    #[path = "../program/TRAN_Output_HKS.rs"]
    pub mod TRAN_Output_HKS;
    #[path = "../program/TRAN_Output_HKS_Write_Grid.rs"]
    pub mod TRAN_Output_HKS_Write_Grid;
    #[path = "../program/TRAN_Output_Trans_HS.rs"]
    pub mod TRAN_Output_Trans_HS;
    #[path = "../program/TRAN_Poisson.rs"]
    pub mod TRAN_Poisson;
    #[path = "../program/TRAN_Print.rs"]
    pub mod TRAN_Print;
    #[path = "../program/TRAN_Print_Grid.rs"]
    pub mod TRAN_Print_Grid;
    #[path = "../program/TRAN_RestartFile.rs"]
    pub mod TRAN_RestartFile;
    #[path = "../program/TRAN_Set_CentOverlap.rs"]
    pub mod TRAN_Set_CentOverlap;
    #[path = "../program/TRAN_Set_CentOverlap_NC.rs"]
    pub mod TRAN_Set_CentOverlap_NC;
    #[path = "../program/TRAN_Set_Electrode_Grid.rs"]
    pub mod TRAN_Set_Electrode_Grid;
    #[path = "../program/TRAN_Set_IntegPath.rs"]
    pub mod TRAN_Set_IntegPath;
    #[path = "../program/TRAN_Set_MP.rs"]
    pub mod TRAN_Set_MP;
    #[path = "../program/TRAN_Set_SurfOverlap.rs"]
    pub mod TRAN_Set_SurfOverlap;
    #[path = "../program/TRAN_Set_SurfOverlap_NC.rs"]
    pub mod TRAN_Set_SurfOverlap_NC;
    #[path = "../program/TRAN_Set_Value.rs"]
    pub mod TRAN_Set_Value;
    #[path = "../program/TRAN_adjust_Ngrid.rs"]
    pub mod TRAN_adjust_Ngrid;
    #[path = "../program/Total_Energy.rs"]
    pub mod Total_Energy;
    #[path = "../program/Unfolding_Bands.rs"]
    pub mod Unfolding_Bands;
    #[path = "../program/VH_AtomF.rs"]
    pub mod VH_AtomF;
    pub mod VNAF;
    #[path = "../program/Voronoi_Charge.rs"]
    pub mod Voronoi_Charge;
    #[path = "../program/Voronoi_Orbital_Moment.rs"]
    pub mod Voronoi_Orbital_Moment;
    #[path = "../program/XC_CA_LSDA.rs"]
    pub mod XC_CA_LSDA;
    #[path = "../program/XC_Ceperly_Alder.rs"]
    pub mod XC_Ceperly_Alder;
    #[path = "../program/XC_EX.rs"]
    pub mod XC_EX;
    #[path = "../program/XC_PBE.rs"]
    pub mod XC_PBE;
    #[path = "../program/XC_PW92C.rs"]
    pub mod XC_PW92C;
    #[path = "../program/dampingF.rs"]
    pub mod dampingF;
    #[path = "../program/deri_dampingF.rs"]
    pub mod deri_dampingF;
    pub mod dtime;
    #[path = "../program/example_openmx_api.rs"]
    pub mod example_openmx_api;
    #[path = "../program/exx.rs"]
    pub mod exx;
    #[path = "../program/exx_debug.rs"]
    pub mod exx_debug;
    #[path = "../program/exx_file_eri.rs"]
    pub mod exx_file_eri;
    #[path = "../program/exx_file_overlap.rs"]
    pub mod exx_file_overlap;
    #[path = "../program/exx_index.rs"]
    pub mod exx_index;
    #[path = "../program/exx_interface_openmx.rs"]
    pub mod exx_interface_openmx;
    #[path = "../program/exx_log.rs"]
    pub mod exx_log;
    #[path = "../program/exx_rhox.rs"]
    pub mod exx_rhox;
    #[path = "../program/exx_step1.rs"]
    pub mod exx_step1;
    #[path = "../program/exx_step2.rs"]
    pub mod exx_step2;
    #[path = "../program/exx_vector.rs"]
    pub mod exx_vector;
    #[path = "../program/exx_xc.rs"]
    pub mod exx_xc;
    #[path = "../program/init.rs"]
    pub mod init;
    #[path = "../program/init_alloc_first.rs"]
    pub mod init_alloc_first;
    #[path = "../program/iterout.rs"]
    pub mod iterout;
    #[path = "../program/iterout_md.rs"]
    pub mod iterout_md;
    // The original C prototypes of dstedc_ and dsteqr_ (int result, no hidden
    // CHARACTER length) differ from the Fortran-ABI declarations that the
    // bundled ELPA port uses in port_elpa.rs; both keep their original call form.
    #[allow(clashing_extern_declarations)]
    #[path = "../program/lapack_dstedc1.rs"]
    pub mod lapack_dstedc1;
    #[allow(clashing_extern_declarations)]
    #[path = "../program/lapack_dstedc2.rs"]
    pub mod lapack_dstedc2;
    #[allow(clashing_extern_declarations)]
    #[path = "../program/lapack_dstedc3.rs"]
    pub mod lapack_dstedc3;
    #[path = "../program/lapack_dstegr1.rs"]
    pub mod lapack_dstegr1;
    #[path = "../program/lapack_dstegr2.rs"]
    pub mod lapack_dstegr2;
    #[path = "../program/lapack_dstegr3.rs"]
    pub mod lapack_dstegr3;
    #[allow(clashing_extern_declarations)]
    #[path = "../program/lapack_dsteqr1.rs"]
    pub mod lapack_dsteqr1;
    #[path = "../program/lapack_dstevx1.rs"]
    pub mod lapack_dstevx1;
    #[path = "../program/lapack_dstevx2.rs"]
    pub mod lapack_dstevx2;
    #[path = "../program/lapack_dstevx3.rs"]
    pub mod lapack_dstevx3;
    #[path = "../program/lapack_dstevx4.rs"]
    pub mod lapack_dstevx4;
    #[path = "../program/lapack_dstevx5.rs"]
    pub mod lapack_dstevx5;
    #[path = "../program/leakdetect.rs"]
    pub mod leakdetect;
    #[path = "../program/malloc_multidimarray.rs"]
    pub mod malloc_multidimarray;
    #[path = "../program/mimic_sse.rs"]
    pub mod mimic_sse;
    #[path = "../program/neb.rs"]
    pub mod neb;
    #[path = "../program/neb_check.rs"]
    pub mod neb_check;
    #[path = "../program/neb_run.rs"]
    pub mod neb_run;
    #[path = "../program/openmx.rs"]
    pub mod openmx;
    #[path = "../program/openmx_api.rs"]
    pub mod openmx_api;
    pub mod openmx_common;
    #[path = "../program/out_openmx_lpq.rs"]
    pub mod out_openmx_lpq;
    #[path = "../program/outputfile1.rs"]
    pub mod outputfile1;
    #[path = "../program/readfile.rs"]
    pub mod readfile;
    #[path = "../program/truncation.rs"]
    pub mod truncation;
    pub mod xyz2spherical;
    #[path = "../program/zero_cfrac.rs"]
    pub mod zero_cfrac;

    // Variants that the original makefile does not build and that no original source
    // calls. The default build excludes these variants.
    #[cfg(feature = "source-variants")]
    #[path = "../program/Band_DFT_Col_NEGF.rs"]
    pub mod Band_DFT_Col_NEGF;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Cluster_DFT_OptOrb.rs"]
    pub mod Cluster_DFT_OptOrb;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Embedded_GFM.rs"]
    pub mod Embedded_GFM;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Hamiltonian_NC_Hs2.rs"]
    pub mod Hamiltonian_NC_Hs2;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Occupation_Number_LDA_U-0.rs"]
    pub mod Occupation_Number_LDA_U_0;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Occupation_Number_LDA_U-2.rs"]
    pub mod Occupation_Number_LDA_U_2;
    #[cfg(feature = "source-variants")]
    #[path = "../program/OutData_Binary.rs"]
    pub mod OutData_Binary;
    // The reference cannot compile TRAN_Band.c (undeclared names); only the test
    // feature compiles it, with those names as external objects.
    #[cfg(feature = "port-test-tran-band")]
    #[path = "../program/TRAN_Band.rs"]
    pub mod TRAN_Band;
    #[cfg(feature = "source-variants")]
    #[path = "../program/TRAN_Band_Col.rs"]
    pub mod TRAN_Band_Col;
    #[cfg(feature = "source-variants")]
    #[path = "../program/TRAN_Calc_SurfGreen_Sanvito.rs"]
    pub mod TRAN_Calc_SurfGreen_Sanvito;
    #[cfg(feature = "source-variants")]
    #[path = "../program/TRAN_Input_std_Atoms0.rs"]
    pub mod TRAN_Input_std_Atoms0;
    #[cfg(feature = "source-variants")]
    #[path = "../program/Unfolding_Bands.c.rs"]
    pub mod Unfolding_Bands_c;
}
pub use src::{
    dtime, openmx_common, xyz2spherical, Gaunt, PrintMemory, RF_BesselF, SetPara_DFT, Set_OLP_Kin,
    Spherical_Bessel, FT_VNA, VNAF,
};

pub use src::{Gauss_Legendre, Nonlocal_RadialF, RadialF, FT_NLP, FT_PAO};

pub use src::{Dr_KumoF, Dr_RadialF};

pub use src::{Get_OneD_HS_Col, Make_Comm_Worlds};

pub use src::{Hamiltonian_Cluster_Hs, Overlap_Cluster_Ss, DFT};

// Without this cfg Inputtools and malloc_multidimarray would call the C library past native.rs.
#[cfg(not(port_system_boundary))]
compile_error!("runtime/source/build.rs must set cfg(port_system_boundary)");
