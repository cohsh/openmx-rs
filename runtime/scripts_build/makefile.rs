//! Port of `source/makefile`: OpenMX's build and distribution recipes on the
//! Rust build.
//!
//! The original compiles every C/Fortran source with `$(CC)`/`$(FC)` into an
//! object, links each program from its object list (`OBJS`, `OBJ_jx`,
//! `OBJS_ESP`, ... kept below with their original names and order) and copies
//! programs into `DESTDIR` (`../work`). [`Port_targets`] maps each original
//! program or library to the Cargo product that builds its Rust modules.
//! `makefile TARGET...` builds the products with
//! `cargo build --release`, places each program in the current directory
//! under its original name (as `make` leaves `./openmx`), and performs the
//! original copy recipes: `all` copies `PROG` and `UTIL` to `DESTDIR`,
//! `install` copies `PROG`, and the utilities whose recipes end with
//! `cp X $(DESTDIR)/X` copy themselves. An object target `X.o` builds the
//! first original program whose link set contains it (its source is compiled
//! there). `clean` removes the files that the original names from the current
//! directory and runs `cargo clean` for the root package, whose objects are in
//! Cargo's folder. The `cp` and `rm` of the recipes are those of `Port_shell`.
//! `DESTDIR=...` on the command line overrides `DESTDIR`. The site settings
//! map onto the environment that the Rust build scripts read, whose names and
//! meaning are those of `runtime/Port_link.rs`: the compiler command of
//! `CC=...` (or `API_CC=...` for the API recipes) is the MPI compiler wrapper,
//! and the `-L` directories of `LIB=...` come before the library directories
//! of the environment. A relative path is
//! taken from the current directory, as in `make`. The libraries of each
//! program are fixed by the build script of its crate. Only the Fortran
//! module interface needs `FC` (default `mpifort`). The example inherits
//! `API_FC` as in the original. C compiler options and `CFLAGS` do not apply.
//! `-jN` and `-j [N]` limit the jobs of each `cargo build`. Goals run in order.
//! Other make options and command-line variables are outside the ported domain.
//! Targets the original cannot build (a missing source) fail as in `make`.
//! The repository root is this crate's `../..`, or `PORT_OPENMX_RS_ROOT`.
#![allow(non_snake_case, non_upper_case_globals, non_camel_case_types)]

use crate::Port_link::{PORT_ENV_LIB_DIRS, PORT_ENV_MPICC};
use crate::Port_shell::{Port_Bytes, Port_Sh, Port_W, Port_cp, Port_outside, Port_rm};
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::iter::Peekable;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Original `PROG`.
pub const PROG: &str = "openmx";
/// Original `DESTDIR`.
pub const DESTDIR: &str = "../work";
/// Original `API_LIB`.
pub const API_LIB: &str = "libopenmx_api.a";
/// Original `PIC_API_LIB`.
pub const PIC_API_LIB: &str = "libopenmx_api_pic.a";

/// Original `OBJS` (openmx link set; the bundled ELPA objects are appended by `OBJS += ...`), in order.
pub const OBJS: &[&str] = &[
    "openmx.o",
    "openmx_common.o",
    "Input_std.o",
    "Inputtools.o",
    "init.o",
    "LU_inverse.o",
    "ReLU_inverse.o",
    "truncation.o",
    "readfile.o",
    "FT_PAO.o",
    "FT_NLP.o",
    "FT_ProExpn_VNA.o",
    "FT_VNA.o",
    "FT_ProductPAO.o",
    "Hamiltonian_Cluster.o",
    "Hamiltonian_Cluster_Hs.o",
    "Hamiltonian_Cluster_NC_Hs2.o",
    "Hamiltonian_Band_NC_Hs2.o",
    "Overlap_Cluster_NC_Ss2.o",
    "Overlap_Band_NC_Ss2.o",
    "Overlap_Cluster.o",
    "Overlap_Cluster_Ss.o",
    "Overlap_Cluster_LNO_Ss.o",
    "Set_ContMat_Cluster_LNO.o",
    "Hamiltonian_Band.o",
    "Matrix_Band_LNO.o",
    "Overlap_Band.o",
    "Hamiltonian_Cluster_NC.o",
    "Hamiltonian_Band_NC.o",
    "Hamiltonian_Cluster_SO.o",
    "Get_OneD_HS_Col.o",
    "SetPara_DFT.o",
    "XC_Ceperly_Alder.o",
    "XC_CA_LSDA.o",
    "XC_PW92C.o",
    "XC_PBE.o",
    "XC_EX.o",
    "DFT.o",
    "Mixing_DM.o",
    "Mixing_H.o",
    "Mixing_V.o",
    "Force.o",
    "Stress.o",
    "Poisson.o",
    "Poisson_ESM.o",
    "Cluster_DFT_Col.o",
    "Cluster_DFT_NonCol.o",
    "Cluster_DFT_Dosout.o",
    "Cluster_DFT_ON2.o",
    "Cluster_DFT_Col_LNO.o",
    "Band_DFT_Col.o",
    "Band_DFT_NonCol.o",
    "Band_DFT_NonCol_GB.o",
    "Band_DFT_kpath.o",
    "Band_DFT_kpath_LNO.o",
    "Band_DFT_MO.o",
    "Cluster_DFT_Col_CWF.o",
    "Cluster_DFT_NonCol_CWF.o",
    "Band_DFT_Col_CWF.o",
    "Band_DFT_NonCol_CWF.o",
    "Unfolding_Bands.o",
    "Band_DFT_Dosout.o",
    "Set_Density_Grid.o",
    "Set_Orbitals_Grid.o",
    "Set_Aden_Grid.o",
    "Gauss_Legendre.o",
    "zero_cfrac.o",
    "xyz2spherical.o",
    "AngularF.o",
    "RadialF.o",
    "Dr_RadialF.o",
    "PhiF.o",
    "VNAF.o",
    "Dr_VNAF.o",
    "VH_AtomF.o",
    "Dr_VH_AtomF.o",
    "RF_BesselF.o",
    "QuickSort.o",
    "Nonlocal_RadialF.o",
    "KumoF.o",
    "Dr_KumoF.o",
    "Mulliken_Charge.o",
    "Occupation_Number_LDA_U.o",
    "Eff_Hub_Pot.o",
    "Coulomb_Interaction.o",
    "EulerAngle_Spin.o",
    "Smoothing_Func.o",
    "Orbital_Moment.o",
    "Pot_NeutralAtom.o",
    "Simple_Mixing_DM.o",
    "DIIS_Mixing_DM.o",
    "ADIIS_Mixing_DM.o",
    "GR_Pulay_DM.o",
    "Kerker_Mixing_Rhok.o",
    "DIIS_Mixing_Rhok.o",
    "Total_Energy.o",
    "Contract_Hamiltonian.o",
    "Contract_iHNL.o",
    "Cont_Matrix0.o",
    "Cont_Matrix1.o",
    "Cont_Matrix2.o",
    "Cont_Matrix3.o",
    "Cont_Matrix4.o",
    "Opt_Contraction.o",
    "Initial_CntCoes.o",
    "Initial_CntCoes2.o",
    "Set_XC_Grid.o",
    "Get_Orbitals.o",
    "Get_dOrbitals.o",
    "Get_Cnt_Orbitals.o",
    "Get_Cnt_dOrbitals.o",
    "Gaunt.o",
    "Find_CGrids.o",
    "MD_pac.o",
    "RestartFileDFT.o",
    "Output_CompTime.o",
    "Merge_LogFile.o",
    "Make_FracCoord.o",
    "Make_InputFile_with_FinalCoord.o",
    "Output_Energy_Decomposition.o",
    "Divide_Conquer.o",
    "Divide_Conquer_LNO.o",
    "Krylov.o",
    "Divide_Conquer_Dosout.o",
    "EGAC_DFT.o",
    "LNO.o",
    "Calc_LNAO.o",
    "Calc_LNBO.o",
    "Eigen_lapack.o",
    "Eigen_lapack2.o",
    "Eigen_lapack3.o",
    "EigenBand_lapack.o",
    "Eigen_PReHH.o",
    "BroadCast_ReMatrix.o",
    "Eigen_PHH.o",
    "BroadCast_ComplexMatrix.o",
    "lapack_dstedc1.o",
    "lapack_dstedc2.o",
    "lapack_dstedc3.o",
    "lapack_dstegr1.o",
    "lapack_dstegr2.o",
    "lapack_dstegr3.o",
    "lapack_dstevx1.o",
    "lapack_dstevx2.o",
    "lapack_dstevx3.o",
    "lapack_dstevx4.o",
    "lapack_dstevx5.o",
    "lapack_dsteqr1.o",
    "Nonlocal_Basis.o",
    "Set_OLP_Kin.o",
    "Set_Nonlocal.o",
    "Set_ProExpn_VNA.o",
    "Set_CoreHoleMatrix.o",
    "Set_XMCD_penalty.o",
    "Set_OLP_p.o",
    "Set_Hamiltonian.o",
    "Set_Vpot.o",
    "Voronoi_Charge.o",
    "Voronoi_Orbital_Moment.o",
    "Fuzzy_Weight.o",
    "dampingF.o",
    "deri_dampingF.o",
    "Spherical_Bessel.o",
    "iterout.o",
    "iterout_md.o",
    "Allocate_Arrays.o",
    "Free_Arrays.o",
    "CWF2W90.o",
    "Init_List_YOUSO.o",
    "outputfile1.o",
    "malloc_multidimarray.o",
    "PrintMemory.o",
    "PrintMemory_Fix.o",
    "dtime.o",
    "OutData.o",
    "init_alloc_first.o",
    "File_CntCoes.o",
    "SCF2File.o",
    "mimic_sse.o",
    "Make_Comm_Worlds.o",
    "Set_Allocate_Atom2CPU.o",
    "Cutoff.o",
    "Generating_MP_Special_Kpt.o",
    "Maketest.o",
    "Runtest.o",
    "Memory_Leak_test.o",
    "Force_test.o",
    "Stress_test.o",
    "Show_DFT_DATA.o",
    "Generate_Wannier.o",
    "TRAN_Allocate.o",
    "TRAN_DFT.o",
    "TRAN_DFT_Dosout.o",
    "TRAN_Apply_Bias2e.o",
    "TRAN_Deallocate_Electrode_Grid.o",
    "TRAN_Deallocate_RestartFile.o",
    "TRAN_RestartFile.o",
    "TRAN_Calc_CentGreen.o",
    "TRAN_Input_std.o",
    "TRAN_Set_CentOverlap.o",
    "TRAN_Calc_CentGreenLesser.o",
    "TRAN_Input_std_Atoms.o",
    "TRAN_Set_Electrode_Grid.o",
    "TRAN_Calc_GridBound.o",
    "TRAN_Set_IntegPath.o",
    "TRAN_Output_HKS.o",
    "TRAN_Set_MP.o",
    "TRAN_Calc_SelfEnergy.o",
    "TRAN_Output_Trans_HS.o",
    "TRAN_Calc_Hopping_G.o",
    "TRAN_Calc_SurfGreen.o",
    "TRAN_Set_SurfOverlap.o",
    "TRAN_Add_Density_Lead.o",
    "TRAN_Add_ADensity_Lead.o",
    "TRAN_Set_Value.o",
    "TRAN_Poisson.o",
    "TRAN_adjust_Ngrid.o",
    "TRAN_Print.o",
    "TRAN_Print_Grid.o",
    "Lapack_LU_inverse.o",
    "TRAN_Distribute_Node.o",
    "TRAN_Output_HKS_Write_Grid.o",
    "TRAN_Credit.o",
    "TRAN_Check_Region_Lead.o",
    "TRAN_Check_Region.o",
    "TRAN_Check_Input.o",
    "DFTDvdW_init.o",
    "DFTD3vdW_init.o",
    "neb.o",
    "neb_run.o",
    "neb_check.o",
    "TRAN_Allocate_NC.o",
    "TRAN_DFT_NC.o",
    "TRAN_Set_CentOverlap_NC.o",
    "TRAN_Set_SurfOverlap_NC.o",
    "TRAN_Calc_OneTransmission.o",
    "TRAN_Main_Analysis.o",
    "TRAN_Main_Analysis_NC.o",
    "MTRAN_EigenChannel.o",
    "TRAN_Channel_Functions.o",
    "TRAN_Channel_Output.o",
    "TRAN_Calc_CurrentDensity.o",
    "TRAN_CDen_Main.o",
    "elpa1.o",
    "solve_evp_real.o",
    "solve_evp_complex.o",
    "NBO_Cluster.o",
    "NBO_Krylov.o",
    "Population_Analysis_Wannier.o",
    "Population_Analysis_Wannier2.o",
    "NabraMatrixElements.o",
    "Set_dOrbitals_Grid.o",
    "Calc_optical.o",
    "Band_DFT_NonCol_Optical.o",
    "Cluster_DFT_Optical.o",
    "leakdetect.o",
    "Band_DFT_Col_Optical_ScaLAPACK.o",
    "Cluster_DFT_Optical_ScaLAPACK.o",
    "out_openmx_lpq.o",
    "Allocate_DM_for_LPQ.o",
    "Cluster_DFT_Col_DMmu.o",
    "Cluster_DFT_NonCol_DMmu.o",
    "Band_DFT_Col_DMmu.o",
    "Band_DFT_NonCol_DMmu.o",
    "Electric_Polarization_BandCol.o",
    "Electric_Polarization_BandNonCol.o",
    "mod_precision.o",
    "elpa_utilities.o",
    "elpa1_compute_real.o",
    "elpa1_compute_complex.o",
    "aligned_mem.o",
    "elpa2_determine_workload.o",
    "mod_redist_band_real.o",
    "mod_redist_band_complex.o",
    "mod_pack_unpack_cpu_real.o",
    "mod_pack_unpack_cpu_complex.o",
    "real.o",
    "complex.o",
    "mod_single_hh_trafo_real.o",
    "mod_compute_hh_trafo_real.o",
    "mod_compute_hh_trafo_complex.o",
    "elpa2_compute_real.o",
    "elpa2_compute_complex.o",
    "elpa_solve_evp_real_2stage_double_impl.o",
    "elpa_solve_evp_complex_2stage_double_impl.o",
];

/// Both archives replace the program entry with the API entry. The Python
/// extension links the PIC archive separately from its CPython entry.
pub const API_OBJS: &[&str] = &{
    let mut Port_objects = ["openmx_api.o"; OBJS.len()];
    let mut Port_i = 1;
    while Port_i < OBJS.len() {
        Port_objects[Port_i - 1] = OBJS[Port_i];
        Port_i += 1;
    }
    Port_objects
};
pub const PIC_API_OBJS: &[&str] = API_OBJS;

/// Original `OBJ_jx`.
pub const OBJ_jx: &[&str] = &[
    "Inputtools.o",
    "read_scfout.o",
    "jx_quicksort.o",
    "jx_LNO.o",
    "jx_config.o",
    "jx_tools.o",
    "jx_cluster.o",
    "jx_band_psum.o",
    "jx_band_indiv.o",
    "jx.o",
];

/// Original `OBJS_elpa_col`.
pub const OBJS_elpa_col: &[&str] = &[
    "elpa_col.o",
    "elpa1.o",
    "solve_evp_real.o",
    "solve_evp_complex.o",
    "mod_precision.o",
    "elpa_utilities.o",
    "elpa1_compute_real.o",
    "elpa1_compute_complex.o",
    "aligned_mem.o",
    "elpa2_determine_workload.o",
    "mod_redist_band_real.o",
    "mod_redist_band_complex.o",
    "mod_pack_unpack_cpu_real.o",
    "mod_pack_unpack_cpu_complex.o",
    "real.o",
    "complex.o",
    "mod_single_hh_trafo_real.o",
    "mod_compute_hh_trafo_real.o",
    "mod_compute_hh_trafo_complex.o",
    "elpa2_compute_real.o",
    "elpa2_compute_complex.o",
    "elpa_solve_evp_real_2stage_double_impl.o",
    "elpa_solve_evp_complex_2stage_double_impl.o",
];

/// Original `OBJS_elpa_noncol`.
pub const OBJS_elpa_noncol: &[&str] = &[
    "elpa_noncol.o",
    "elpa1.o",
    "solve_evp_real.o",
    "solve_evp_complex.o",
    "mod_precision.o",
    "elpa_utilities.o",
    "elpa1_compute_real.o",
    "elpa1_compute_complex.o",
    "aligned_mem.o",
    "elpa2_determine_workload.o",
    "mod_redist_band_real.o",
    "mod_redist_band_complex.o",
    "mod_pack_unpack_cpu_real.o",
    "mod_pack_unpack_cpu_complex.o",
    "real.o",
    "complex.o",
    "mod_single_hh_trafo_real.o",
    "mod_compute_hh_trafo_real.o",
    "mod_compute_hh_trafo_complex.o",
    "elpa2_compute_real.o",
    "elpa2_compute_complex.o",
    "elpa_solve_evp_real_2stage_double_impl.o",
    "elpa_solve_evp_complex_2stage_double_impl.o",
];

/// Original `OBJS_ESP`.
pub const OBJS_ESP: &[&str] = &["esp.o", "Inputtools.o"];

/// Original `OBJS_polB`.
pub const OBJS_polB: &[&str] = &["polB.o", "read_scfout.o"];

/// Original `OBJS_calB`.
pub const OBJS_calB: &[&str] = &["calB.o", "read_scfout.o"];

/// Original `OBJS_Z2FH`.
pub const OBJS_Z2FH: &[&str] = &["Z2FH.o", "read_scfout.o"];

/// Original `UTIL` (the utilities of `all`).
pub const UTIL: &[&str] = &[
    "DosMain",
    "cohp",
    "jx",
    "analysis_example",
    "esp",
    "polB",
    "calB",
    "Z2FH",
    "bandgnu13",
    "bin2txt",
    "cube2xsf",
    "intensity_map",
    "md2axsf",
    "tp",
    "kSpin",
    "BandDispersion",
    "ADenBand",
    "FermiLoop",
    "GridCalc",
    "MulPOnly",
    "MulPCalc",
    "gcube2oned",
    "cif2omx",
    "diff_gcube",
    "add_gcube",
    "diff_geo",
];

/// What builds an original target.
#[derive(Clone, Copy)]
pub enum Port_product {
    /// A Cargo binary of a manifest (relative to the repository root) with features.
    Port_bin(&'static str, &'static str, &'static str),
    /// A Cargo library of a manifest with options; the library file is copied
    /// under the original product name.
    Port_lib(&'static str, &'static str, &'static str, &'static str),
    /// No Rust product: the original target itself cannot be built.
    Port_missing(&'static str),
}

/// One original program or library target.
pub struct Port_target {
    pub Port_name: &'static str,
    /// Original prerequisites, including the names of required archives.
    pub Port_prerequisites: &'static [&'static str],
    pub Port_product: Port_product,
    /// The original recipe ends with `cp NAME $(DESTDIR)/NAME`.
    pub Port_copy: bool,
}

const Port_root: &str = "Cargo.toml";
const Port_api_product: Port_product = Port_product::Port_lib(
    "runtime/source/Cargo.toml",
    "libopenmx_source.a",
    "--no-default-features",
    "native,program",
);

macro_rules! Port_bin {
    ($Port_n:expr, $Port_p:expr, $Port_f:expr, $Port_c:expr) => {
        Port_target {
            Port_name: $Port_n,
            Port_prerequisites: $Port_p,
            Port_product: Port_product::Port_bin(Port_root, $Port_n, $Port_f),
            Port_copy: $Port_c,
        }
    };
}

/// The original program and library targets in makefile order.
pub static Port_targets: &[Port_target] = &[
    Port_bin!("openmx", OBJS, "source-program", false),
    Port_target {
        Port_name: API_LIB,
        Port_prerequisites: API_OBJS,
        Port_product: Port_api_product,
        Port_copy: false,
    },
    Port_bin!(
        "example_openmx_api",
        &["example_openmx_api.o", API_LIB],
        "source-program",
        false
    ),
    Port_bin!(
        "example_openmx_api_f08",
        &["example_openmx_api_f08.o", "openmx_api_f08.o", API_LIB],
        "source-program",
        false
    ),
    Port_target {
        Port_name: PIC_API_LIB,
        Port_prerequisites: PIC_API_OBJS,
        Port_product: Port_api_product,
        Port_copy: false,
    },
    Port_target {
        Port_name: "pyapi",
        Port_prerequisites: &[PIC_API_LIB, "pyopenmx_api.o"],
        Port_product: Port_product::Port_lib(
            "runtime/python/Cargo.toml",
            "libpyopenmx_api.so",
            "",
            "",
        ),
        Port_copy: false,
    },
    Port_bin!(
        "DosMain",
        &[
            "DosMain.o",
            "Inputtools.o",
            "malloc_multidimarray.o",
            "Tetrahedron_Blochl.o"
        ],
        "source-dos",
        true
    ),
    Port_bin!(
        "cohp",
        &["cohp.o", "Inputtools.o", "Tetrahedron_Blochl.o"],
        "source-dos",
        true
    ),
    Port_bin!("jx", OBJ_jx, "source-jx", true),
    Port_bin!("tp", &["tp.o", "read_scfout.o"], "source-postprocess", true),
    Port_bin!(
        "analysis_example",
        &["analysis_example.o", "read_scfout.o"],
        "source-postprocess",
        true
    ),
    Port_bin!(
        "analysis_cwf_col",
        &["analysis_cwf_col.o"],
        "source-analysis",
        true
    ),
    Port_bin!(
        "analysis_cwf_noncol",
        &["analysis_cwf_noncol.o"],
        "source-analysis",
        true
    ),
    Port_bin!(
        "1d_periodic_well",
        &["1d_periodic_well.o"],
        "source-standalone-tools",
        true
    ),
    Port_bin!(
        "elpa_col",
        OBJS_elpa_col,
        "source-reference-tests-elpa",
        true
    ),
    Port_bin!(
        "elpa_noncol",
        OBJS_elpa_noncol,
        "source-reference-tests-elpa",
        true
    ),
    Port_bin!("esp", OBJS_ESP, "source-analysis", true),
    Port_bin!(
        "check_lead",
        &["check_lead.o", "Inputtools.o"],
        "source-standalone-tools",
        true
    ),
    Port_bin!(
        "OpticalConductivityMain",
        &[
            "OpticalConductivityMain.o",
            "Inputtools.o",
            "malloc_multidimarray.o"
        ],
        "source-dos",
        true
    ),
    Port_bin!("polB", OBJS_polB, "source-analysis", true),
    Port_bin!("calB", OBJS_calB, "source-analysis", true),
    Port_bin!("Z2FH", OBJS_Z2FH, "source-analysis", true),
    Port_bin!("test_mpi", &["test_mpi.o"], "source-reference-tests", true),
    Port_target {
        Port_name: "MAIN_TRAN_Display_Gridvalue",
        Port_prerequisites: &[
            "MAIN_TRAN_Display_Gridvalue.o",
            "TRAN_Read.o",
            "TRAN_Print.o",
        ],
        Port_product: Port_product::Port_missing("MAIN_TRAN_Display_Gridvalue.o"),
        Port_copy: false,
    },
    Port_bin!("bandgnu13", &["bandgnu13.c"], "source-postprocess", false),
    Port_bin!("bin2txt", &["bin2txt.c"], "source-postprocess", false),
    Port_bin!("cube2xsf", &["cube2xsf.c"], "source-postprocess", false),
    Port_bin!(
        "intensity_map",
        &["intensity_map.c"],
        "source-postprocess",
        false
    ),
    Port_bin!("md2axsf", &["md2axsf.c"], "source-postprocess", false),
    Port_bin!("gcube2oned", &["gcube2oned.c"], "source-postprocess", false),
    Port_bin!("cif2omx", &["cif2omx.c"], "source-postprocess", false),
    Port_bin!("diff_gcube", &["diff_gcube.c"], "source-postprocess", false),
    Port_bin!("add_gcube", &["add_gcube.c"], "source-postprocess", false),
    Port_bin!("diff_geo", &["diff_geo.c"], "source-postprocess", false),
    Port_bin!(
        "kSpin",
        &[
            "kSpin.o",
            "BD.o",
            "read_scfout.o",
            "Inputtools_kSpin.o",
            "Tools_BandCalc.o",
            "GetOrbital.o",
            "EigenValue_Problem.o",
            "Eigen_HH.o",
            "Tools_Search.o",
            "FL.o",
            "GC.o",
            "MO.o",
        ],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "BandDispersion",
        &[
            "BandDispersion.o",
            "read_scfout.o",
            "Inputtools_kSpin.o",
            "Tools_BandCalc.o",
            "GetOrbital.o",
            "EigenValue_Problem.o",
            "Eigen_HH.o",
            "SigmaEK.o",
        ],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "MulPCalc",
        &["MulPCalc.o", "Tools_BandCalc.o", "Inputtools_kSpin.o"],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "ADenBand",
        &["ADenBand.o", "Tools_BandCalc.o", "Inputtools_kSpin.o"],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "FermiLoop",
        &[
            "FermiLoop.o",
            "read_scfout.o",
            "Inputtools_kSpin.o",
            "Tools_BandCalc.o",
            "GetOrbital.o",
            "EigenValue_Problem.o",
            "Eigen_HH.o",
            "SigmaEK.o",
        ],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "GridCalc",
        &[
            "GridCalc.o",
            "read_scfout.o",
            "Inputtools_kSpin.o",
            "Tools_BandCalc.o",
            "GetOrbital.o",
            "EigenValue_Problem.o",
            "Eigen_HH.o",
            "SigmaEK.o",
        ],
        "source-kSpin",
        false
    ),
    Port_bin!(
        "MulPOnly",
        &[
            "MulPOnly.o",
            "read_scfout.o",
            "Inputtools_kSpin.o",
            "EigenValue_Problem.o",
            "Eigen_HH.o",
            "Tools_BandCalc.o",
            "GetOrbital.o",
            "SigmaEK.o",
        ],
        "source-kSpin",
        false
    ),
];

/// Object rules needing an explicit target for their Rust module, or the
/// source the original rule cannot find.
const Port_unlinked: &[(&str, &str)] = &[
    ("Circular_Search.o", "kSpin"),
    ("TRAN_Read.o", "check_lead"),
    ("Cluster_DFT_Col_Optical.o", "!Cluster_DFT_Col_Optical.c"),
    (
        "Cluster_DFT_Col_Optical_ScaLAPACK.o",
        "!Cluster_DFT_Col_Optical_ScaLAPACK.c",
    ),
];

fn Port_find(Port_name: &str) -> Option<&'static Port_target> {
    Port_targets
        .iter()
        .find(|Port_t| Port_t.Port_name == Port_name)
}

fn Port_say(Port_line: &str) {
    let _ = io::stdout().flush();
    eprintln!("makefile: {Port_line}");
}

/// The exit status of a command of a recipe: any but 0 ends the run.
fn Port_ended(Port_goal: &str, Port_status: i32) -> Result<(), String> {
    match Port_status {
        0 => Ok(()),
        _ => Err(format!("*** [{Port_goal}] Error {Port_status}")),
    }
}

struct Port_driver {
    Port_sh: Port_Sh,
    Port_root_dir: PathBuf,
    Port_destdir: String,
    /// The MPI compiler wrapper from the compiler command of `CC=...`.
    Port_mpicc: Option<PathBuf>,
    Port_api_mpicc: Option<PathBuf>,
    Port_fc: String,
    Port_api_fc: Option<String>,
    /// `-L` directories of `LIB=...`.
    Port_lib_dirs: Vec<PathBuf>,
    /// The number of `-jN` or `-j N`.
    Port_jobs: Option<u32>,
}

/// The number of `-jN` or `-j [N]`, whose text after `-j` is `Port_attached`.
/// As GNU make does, `-j` takes the next argument only when it consists of
/// digits; without a number there is no limit. The error is a wrong number.
fn Port_job_limit(
    Port_attached: &str,
    Port_rest: &mut Peekable<impl Iterator<Item = OsString>>,
) -> Result<Option<u32>, String> {
    let Port_digits =
        |Port_text: &OsString| Port_text.as_encoded_bytes().iter().all(u8::is_ascii_digit);
    let Port_number = if Port_attached.is_empty() {
        Port_rest.next_if(Port_digits)
    } else {
        Some(OsString::from(Port_attached))
    };
    let Some(Port_number) = Port_number else {
        return Ok(None);
    };
    let Port_text = Port_number.to_string_lossy();
    match Port_text.parse() {
        Ok(Port_n) if Port_n > 0 && Port_digits(&Port_number) => Ok(Some(Port_n)),
        _ => Err(Port_text.into_owned()),
    }
}

/// The compiler of `CC=...`: its first word, as a path from the current
/// directory when it is one and not a name for `PATH`.
fn Port_compiler(Port_cc: &str) -> io::Result<Option<PathBuf>> {
    match Port_cc.split_whitespace().next() {
        Some(Port_name) if Port_name.contains('/') => std::path::absolute(Port_name).map(Some),
        Port_name => Ok(Port_name.map(PathBuf::from)),
    }
}

/// The directories of the `-L DIR` and `-LDIR` options of `LIB=...`, absolute:
/// a build script runs in the folder of its package.
fn Port_library_directories(Port_lib: &str) -> io::Result<Vec<PathBuf>> {
    let mut Port_words = Port_lib.split_whitespace();
    let mut Port_dirs = Vec::new();
    while let Some(Port_word) = Port_words.next() {
        let Port_dir = match Port_word.strip_prefix("-L") {
            Some("") => Port_words.next().unwrap_or_default(),
            Some(Port_dir) => Port_dir,
            None => continue,
        };
        Port_dirs.push(std::path::absolute(Port_dir)?);
    }
    Ok(Port_dirs)
}

/// The interface in include/ declares the module procedure exported by Rust.
/// GNU Fortran emits the compiler-specific .mod even with -fsyntax-only.
fn Port_f08_command(
    Port_root_dir: &Path,
    FC: &str,
    API_FC: Option<&str>,
    Port_goal: &str,
) -> Result<Vec<Port_Bytes>, String> {
    let Port_example = Port_goal == "example_openmx_api_f08";
    let Port_override = API_FC.filter(|_| Port_example);
    let mut Port_args: Vec<_> = Port_override
        .unwrap_or(FC)
        .split_whitespace()
        .filter(|Port_word| !Port_example || Port_override.is_some() || *Port_word != "-ipo")
        .map(|Port_word| Port_word.as_bytes().to_vec())
        .collect();
    if Port_args.is_empty() {
        return Err(format!("*** [{Port_goal}] empty Fortran compiler command"));
    }
    Port_args.push(b"-fsyntax-only".to_vec());
    Port_args.push(
        Port_root_dir
            .join("include/openmx_api_f08.f90")
            .as_os_str()
            .as_bytes()
            .to_vec(),
    );
    Ok(Port_args)
}

/// The extension suffix names one file in the current directory.
fn Port_pyapi_name(Port_suffix: &[u8]) -> Result<String, String> {
    let Port_suffix = std::str::from_utf8(Port_suffix)
        .map_err(|Port_e| format!("python3-config: {Port_e}"))?
        .trim_end_matches('\n');
    if !Port_suffix.starts_with('.') || Port_suffix.contains(['/', '\0', '\n']) {
        return Err("python3-config: invalid extension suffix".into());
    }
    Ok(format!("pyopenmx_api{Port_suffix}"))
}

impl Port_driver {
    /// `cargo build --release` of one product; returns the produced file.
    fn Port_cargo(&self, Port_t: &Port_target, Port_goal: &str) -> Result<PathBuf, String> {
        if Port_t.Port_prerequisites.contains(&"openmx_api_f08.o") {
            let Port_args = Port_f08_command(
                &self.Port_root_dir,
                &self.Port_fc,
                self.Port_api_fc.as_deref(),
                Port_goal,
            )?;
            Port_ended(
                "openmx_api_f08.o",
                self.Port_sh.Port_run(688, &Port_args, Stdio::inherit()),
            )?;
            if !Path::new("openmx_api_f08.mod").is_file() {
                return Err("*** [openmx_api_f08.o] missing openmx_api_f08.mod".into());
            }
        }
        let Port_product = Port_t.Port_product;
        let (Port_manifest, Port_args, Port_file): (&str, Vec<String>, &str) = match Port_product {
            Port_product::Port_bin(Port_m, Port_b, Port_f) => (
                Port_m,
                vec![
                    "--bin".into(),
                    Port_b.into(),
                    "--features".into(),
                    Port_f.into(),
                ],
                Port_b,
            ),
            Port_product::Port_lib(Port_m, Port_l, Port_x, Port_f) => {
                let mut Port_v = vec!["--lib".to_string()];
                if !Port_x.is_empty() {
                    Port_v.push(Port_x.into());
                }
                if !Port_f.is_empty() {
                    Port_v.push("--features".into());
                    Port_v.push(Port_f.into());
                }
                (Port_m, Port_v, Port_l)
            }
            Port_product::Port_missing(Port_o) => {
                return Err(format!("*** No rule to make target '{Port_o}'.  Stop."));
            }
        };
        let Port_manifest_path = self.Port_root_dir.join(Port_manifest);
        let mut Port_command = Command::new("cargo");
        Port_command.arg("build");
        if matches!(Port_t.Port_name, PIC_API_LIB | "pyapi") {
            // The original pyapi recipe applies -fPIC to both the API
            // objects and the extension. Keep the caller's other rustflags.
            // Cargo separates encoded flags with the ASCII unit separator.
            const ASCII_UNIT_SEPARATOR: u8 = 31;
            let (Port_key, mut Port_flags, Port_separator) =
                match std::env::var_os("CARGO_ENCODED_RUSTFLAGS") {
                    Some(Port_flags) => ("CARGO_ENCODED_RUSTFLAGS", Port_flags, ASCII_UNIT_SEPARATOR),
                    None => (
                        "RUSTFLAGS",
                        std::env::var_os("RUSTFLAGS").unwrap_or_default(),
                        b' ',
                    ),
                };
            if !Port_flags.is_empty() {
                Port_flags.push(std::ffi::OsStr::from_bytes(&[Port_separator]));
            }
            Port_flags.push("-Crelocation-model=pic");
            Port_command.env(Port_key, Port_flags);
        }
        if let Some(Port_jobs) = self.Port_jobs {
            Port_command.arg("--jobs").arg(Port_jobs.to_string());
        }
        let Port_wrapper = match Port_goal {
            "api" | "example_openmx_api" | "example_openmx_api_f08" | "pyapi"
            | "pyopenmx_api.o" => self.Port_api_mpicc.as_ref().or(self.Port_mpicc.as_ref()),
            _ => self.Port_mpicc.as_ref(),
        };
        if let Some(Port_cc) = Port_wrapper {
            Port_command.env(PORT_ENV_MPICC, Port_cc);
        }
        if !self.Port_lib_dirs.is_empty() {
            let mut Port_dirs = self.Port_lib_dirs.clone();
            if let Some(Port_old) = std::env::var_os(PORT_ENV_LIB_DIRS) {
                Port_dirs.extend(std::env::split_paths(&Port_old));
            }
            let Port_joined =
                std::env::join_paths(Port_dirs).map_err(|Port_e| format!("LIB: {Port_e}"))?;
            Port_command.env(PORT_ENV_LIB_DIRS, Port_joined);
        }
        let Port_output = Port_command
            .arg("--release")
            .arg("--manifest-path")
            .arg(&Port_manifest_path)
            .args(&Port_args)
            .arg("--message-format=json-render-diagnostics")
            .stderr(Stdio::inherit())
            .output()
            .map_err(|Port_e| format!("cargo: {Port_e}"))?;
        if !Port_output.status.success() {
            return Err(format!(
                "*** cargo build of '{Port_file}' failed ({})",
                Port_output.status
            ));
        }
        // The compiler-artifact messages name every produced file; the last
        // one naming the product is the final link.
        let Port_text = String::from_utf8_lossy(&Port_output.stdout);
        let Port_needle = format!("/{Port_file}\"");
        let mut Port_found = None;
        for Port_line in Port_text.lines() {
            if !Port_line.contains("\"reason\":\"compiler-artifact\"") {
                continue;
            }
            let mut Port_from = 0;
            while let Some(Port_k) = Port_line[Port_from..].find(&Port_needle) {
                let Port_end = Port_from + Port_k + Port_needle.len() - 1;
                let Port_start = Port_line[..Port_end]
                    .rfind('"')
                    .map_or(0, |Port_i| Port_i + 1);
                Port_found = Some(PathBuf::from(&Port_line[Port_start..Port_end]));
                Port_from = Port_end + 1;
            }
        }
        if let Some(Port_path) = Port_found {
            return Ok(Port_path);
        }
        Err(format!("*** cargo did not report '{Port_file}'"))
    }

    /// `cp NAME... $(DESTDIR)/LAST` in the recipe of a target.
    fn Port_to_destdir(
        &self,
        Port_goal: &str,
        Port_names: &[&str],
        Port_last: &str,
    ) -> Result<(), String> {
        let mut Port_args: Vec<Port_Bytes> = Port_names
            .iter()
            .map(|Port_name| Port_name.as_bytes().to_vec())
            .collect();
        Port_args.push(format!("{}/{Port_last}", self.Port_destdir).into_bytes());
        Port_ended(Port_goal, Port_cp(&self.Port_sh, &Port_args))
    }

    /// Build one original program/library target into the current directory.
    fn Port_build(&self, Port_t: &Port_target, Port_goal: &str) -> Result<(), String> {
        // Cargo handles the objects. The API archives are targets in their
        // own right and must remain beside the linked examples and extension.
        for &Port_name in Port_t.Port_prerequisites {
            if let Some(Port_required) = Port_find(Port_name) {
                self.Port_build(Port_required, Port_goal)?;
            }
        }
        let Port_file = self.Port_cargo(Port_t, Port_goal)?;
        let mut Port_name = Port_t.Port_name.to_string();
        if Port_name == "pyapi" {
            // `-o pyopenmx_api`python3-config --extension-suffix``
            let Port_suffix = Command::new("python3-config")
                .arg("--extension-suffix")
                .output()
                .map_err(|Port_e| format!("python3-config: {Port_e}"))?;
            if !Port_suffix.status.success() {
                return Err(format!(
                    "python3-config --extension-suffix: {}",
                    Port_suffix.status
                ));
            }
            Port_name = Port_pyapi_name(&Port_suffix.stdout)?;
        }
        // As the linker does, replace an old file of that name.
        let _ = fs::remove_file(&Port_name);
        fs::copy(&Port_file, &Port_name).map_err(|Port_e| format!("-o {Port_name}: {Port_e}"))?;
        Port_say(&format!("{} <- {}", Port_name, Port_file.display()));
        if Port_t.Port_copy {
            self.Port_to_destdir(&Port_name, &[&Port_name], &Port_name)?;
        }
        Ok(())
    }

    fn Port_make(&self, Port_goal: &str) -> Result<(), String> {
        let Port_programs = || std::iter::once(PROG).chain(UTIL.iter().copied());
        match Port_goal {
            // all: $(PROG) $(UTIL); cp $(PROG) $(UTIL) $(DESTDIR)/
            "all" => {
                Port_programs().try_for_each(|Port_name| self.Port_make(Port_name))?;
                self.Port_to_destdir(Port_goal, &Port_programs().collect::<Vec<_>>(), "")
            }
            // install: $(PROG); cp $(PROG) $(DESTDIR)/$(PROG)
            "install" => {
                self.Port_make(PROG)?;
                self.Port_to_destdir(Port_goal, &[PROG], PROG)
            }
            // clean: rm -f $(PROG) $(OBJS) $(OBJS_jx) $(UTIL) *.o *.mod *.dbg
            "clean" => {
                let Port_words: Vec<Port_W> = std::iter::once(&PROG)
                    .chain(OBJS)
                    .chain(UTIL)
                    .chain(&["*.o", "*.mod", "*.dbg"])
                    .map(|Port_word| Port_W::U(Port_word.as_bytes()))
                    .collect();
                let Port_files = self.Port_sh.Port_argv(&Port_words);
                Port_ended(Port_goal, Port_rm(&self.Port_sh, "-f", &Port_files))?;
                let Port_status = Command::new("cargo")
                    .arg("clean")
                    .arg("--manifest-path")
                    .arg(self.Port_root_dir.join(Port_root))
                    .status()
                    .map_err(|Port_e| format!("cargo: {Port_e}"))?;
                if Port_status.success() {
                    Ok(())
                } else {
                    Err(format!("*** cargo clean failed ({Port_status})"))
                }
            }
            _ => {
                // Keep the requesting goal for the compiler settings inherited
                // by the archive, including the recursive make of "api".
                let Port_name = if Port_goal == "api" {
                    API_LIB
                } else {
                    Port_goal
                };
                if let Some(Port_t) = Port_find(Port_name) {
                    return self.Port_build(Port_t, Port_goal);
                }
                let Port_t = match Port_unlinked
                    .iter()
                    .find(|(Port_o, _)| *Port_o == Port_goal)
                {
                    Some((_, Port_by)) => match Port_by.strip_prefix('!') {
                        Some(Port_source) => {
                            return Err(format!(
                                "*** No rule to make target '{Port_source}', needed by '{Port_goal}'.  Stop."
                            ));
                        }
                        None => Port_find(Port_by),
                    },
                    None => Port_targets.iter().find(|Port_t| {
                        Port_goal.ends_with(".o") && Port_t.Port_prerequisites.contains(&Port_goal)
                    }),
                };
                let Some(Port_t) = Port_t else {
                    return Err(format!("*** No rule to make target '{Port_goal}'.  Stop."));
                };
                // Only the product that compiles the module is built, as an object
                // target leaves no program in the current directory.
                Port_say(&format!(
                    "{Port_goal}: compiled as part of {}",
                    Port_t.Port_name
                ));
                self.Port_cargo(Port_t, Port_goal).map(|_| ())
            }
        }
    }
}

/// `make [VAR=value]... [TARGET]...` on the Rust build; exit status 2 on the
/// first failing target, as `make` without `-k`.
pub fn Port_main() -> i32 {
    match Port_run() {
        Ok(()) => 0,
        Err(Port_e) => {
            Port_say(&Port_e);
            2
        }
    }
}

fn Port_run() -> Result<(), String> {
    let mut Port_driver = Port_driver {
        Port_sh: Port_Sh::Port_new(),
        Port_root_dir: std::env::var_os("PORT_OPENMX_RS_ROOT")
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")),
        Port_destdir: DESTDIR.to_string(),
        Port_mpicc: None,
        Port_api_mpicc: None,
        Port_fc: "mpifort".into(),
        Port_api_fc: None,
        Port_lib_dirs: Vec::new(),
        Port_jobs: None,
    };
    let mut Port_goals: Vec<String> = Vec::new();
    let mut Port_args = std::env::args_os().skip(1).peekable();
    while let Some(Port_arg) = Port_args.next() {
        let Port_arg = Port_arg
            .into_string()
            .unwrap_or_else(|_| Port_outside(b"an argument that is not UTF-8"));
        if let Some(Port_attached) = Port_arg.strip_prefix("-j") {
            Port_driver.Port_jobs =
                Port_job_limit(Port_attached, &mut Port_args).unwrap_or_else(|Port_number| {
                    Port_outside(format!("the number of jobs {Port_number}").as_bytes())
                });
            continue;
        }
        if Port_arg.starts_with('-') {
            Port_outside(format!("the option {Port_arg} of make").as_bytes());
        }
        match Port_arg.split_once('=') {
            Some(("DESTDIR", Port_v)) => Port_driver.Port_destdir = Port_v.to_string(),
            Some((Port_var @ ("CC" | "API_CC"), Port_v)) => {
                let Port_cc =
                    Port_compiler(Port_v).map_err(|Port_e| format!("{Port_var}: {Port_e}"))?;
                if Port_var == "API_CC" {
                    Port_driver.Port_api_mpicc = Port_cc;
                } else {
                    Port_driver.Port_mpicc = Port_cc;
                }
                Port_say(&format!(
                    "PORT: {Port_var}: the compiler command is passed as {PORT_ENV_MPICC}; its options do not apply"
                ));
            }
            Some(("LIB", Port_v)) => {
                Port_driver.Port_lib_dirs =
                    Port_library_directories(Port_v).map_err(|Port_e| format!("LIB: {Port_e}"))?;
                Port_say(&format!(
                    "PORT: LIB: -L directories are passed as {PORT_ENV_LIB_DIRS}; the Rust build scripts fix the libraries"
                ));
            }
            Some(("FC", Port_v)) => Port_driver.Port_fc = Port_v.into(),
            Some(("API_FC", Port_v)) => Port_driver.Port_api_fc = Some(Port_v.into()),
            Some((Port_var @ ("CFLAGS" | "LIBELPADIR"), _)) => {
                Port_say(&format!(
                    "PORT: {Port_var} belongs to the C and Fortran build of the original; the Rust build does not use it"
                ));
            }
            Some((Port_var, _)) => {
                Port_outside(format!("the setting of the variable {Port_var}").as_bytes());
            }
            None => Port_goals.push(Port_arg),
        }
    }
    if Port_goals.is_empty() {
        Port_goals.push(PROG.to_string());
    }
    for Port_goal in &Port_goals {
        Port_driver.Port_make(Port_goal)?;
    }
    Ok(())
}

#[cfg(test)]
mod Port_tests {
    use super::*;

    #[test]
    fn Port_site_settings_are_absolute() {
        let Port_here = std::env::current_dir().unwrap();
        assert_eq!(
            Port_library_directories("-L../lib -lopenblas -L /opt/lib -lm").unwrap(),
            [Port_here.join("../lib"), PathBuf::from("/opt/lib")]
        );
        assert!(Port_library_directories("-lm -L").is_err());
        assert_eq!(
            Port_compiler("./mpicc -O3").unwrap(),
            Some(Port_here.join("mpicc"))
        );
        assert_eq!(
            Port_compiler("mpicc -O3").unwrap(),
            Some(PathBuf::from("mpicc"))
        );
    }

    #[test]
    fn Port_job_limit_reads_the_option_as_make_does() {
        for (Port_line, Port_limit, Port_left) in [
            ("-j4 jx", Ok(Some(4)), "jx"),
            ("-j 4 jx", Ok(Some(4)), "jx"),
            ("-j jx", Ok(None), "jx"),
            ("-j", Ok(None), ""),
            ("-j 4x jx", Ok(None), "4x jx"),
            ("-j4x jx", Err("4x".to_string()), "jx"),
            ("-j+4 jx", Err("+4".to_string()), "jx"),
            ("-j 0 jx", Err("0".to_string()), "jx"),
        ] {
            let mut Port_args = Port_line.split(' ').map(OsString::from).peekable();
            let Port_option = Port_args.next().unwrap().into_string().unwrap();
            assert_eq!(
                Port_job_limit(&Port_option[2..], &mut Port_args),
                Port_limit,
                "{Port_line}"
            );
            let Port_rest: Vec<OsString> = Port_args.collect();
            assert_eq!(Port_rest.join(" ".as_ref()), *Port_left, "{Port_line}");
        }
    }

    #[test]
    fn Port_every_utility_has_a_target() {
        for Port_name in std::iter::once(&PROG).chain(UTIL) {
            assert!(Port_find(Port_name).is_some(), "{Port_name}");
        }
        for (Port_object, Port_by) in Port_unlinked {
            assert!(
                Port_by.starts_with('!') || Port_find(Port_by).is_some(),
                "{Port_object}"
            );
        }
    }

    #[test]
    fn Port_api_targets() {
        for (Port_name, Port_archive) in [
            ("example_openmx_api", API_LIB),
            ("example_openmx_api_f08", API_LIB),
            ("pyapi", PIC_API_LIB),
        ] {
            let Port_t = Port_find(Port_name).unwrap();
            assert!(Port_t.Port_prerequisites.contains(&Port_archive));
            assert!(Port_find(Port_archive).is_some());
        }
        let Port_objects: Vec<_> = OBJS
            .iter()
            .copied()
            .filter(|&Port_name| Port_name != "openmx.o")
            .chain(["openmx_api.o"])
            .collect();
        for Port_name in [API_LIB, PIC_API_LIB] {
            let Port_t = Port_find(Port_name).unwrap();
            assert_eq!(Port_t.Port_prerequisites, Port_objects.as_slice());
            assert!(matches!(
                Port_t.Port_product,
                Port_product::Port_lib("runtime/source/Cargo.toml", "libopenmx_source.a", _, _)
            ));
        }
        let Port_python = Port_find("pyapi").unwrap();
        assert_eq!(
            Port_python.Port_prerequisites,
            &[PIC_API_LIB, "pyopenmx_api.o"]
        );
        assert!(matches!(
            Port_python.Port_product,
            Port_product::Port_lib("runtime/python/Cargo.toml", "libpyopenmx_api.so", _, _)
        ));
        assert!(Port_find("pyopenmx_api.so").is_none());
    }

    #[test]
    fn Port_f08_uses_the_interface_and_the_requested_compiler() {
        let Port_root_dir = Path::new("project root");
        let Port_example = "example_openmx_api_f08";
        assert!(Port_find(Port_example)
            .unwrap()
            .Port_prerequisites
            .contains(&"openmx_api_f08.o"));
        for (Port_goal, Port_override, Port_expected) in [
            (Port_example, None, "mpifort -Ibindings"),
            (Port_example, Some("other -O2"), "other -O2"),
            ("openmx_api_f08.o", Some("other"), "mpifort -ipo -Ibindings"),
        ] {
            let Port_command = Port_f08_command(
                Port_root_dir,
                "mpifort -ipo -Ibindings",
                Port_override,
                Port_goal,
            )
            .unwrap();
            let Port_words: Vec<_> = Port_expected
                .split_whitespace()
                .chain(["-fsyntax-only", "project root/include/openmx_api_f08.f90"])
                .map(str::as_bytes)
                .collect();
            assert!(Port_command.iter().map(Vec::as_slice).eq(Port_words));
        }
        assert!(Port_f08_command(Port_root_dir, "-ipo", None, Port_example).is_err());
    }

    #[test]
    fn Port_pyapi_requires_an_extension_suffix() {
        assert_eq!(
            Port_pyapi_name(b".cpython-312-x86_64-linux-gnu.so\n").unwrap(),
            "pyopenmx_api.cpython-312-x86_64-linux-gnu.so"
        );
        for Port_bad in ["", "\n", ".so\nother", "./other.so"] {
            assert!(Port_pyapi_name(Port_bad.as_bytes()).is_err());
        }
    }
}
