// Original source: source/DFT.c.
// /**********************************************************************
//   DFT.c:
//
//      DFT.c is a subroutine to perform self-consistent calculations
//      within LDA or GGA.
//
//   Log of DFT.c:
//
//      22/Nov/2001  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn Get_VSZ2(MD_iter: ::core::ffi::c_int);
    fn Set_dOrbitals_Grid(Cnt_kind: ::core::ffi::c_int) -> ::core::ffi::c_double;
    fn Set_Orbitals_Grid(Cnt_kind: ::core::ffi::c_int) -> ::core::ffi::c_double;
    fn Set_Aden_Grid() -> ::core::ffi::c_double;
    fn Set_Density_Grid(
        Cnt_kind: ::core::ffi::c_int,
        Calc_CntOrbital_ON: ::core::ffi::c_int,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Density_Grid_B0: *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn diagonalize_nc_density(Density_Grid_B0: *mut *mut ::core::ffi::c_double);
    fn Mulliken_Charge(mode: *mut ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn LNO(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Calc_LNAO(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Calc_LNBO(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Occupation_Number_LDA_U(
        SCF_iter: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
        dUele: ::core::ffi::c_double,
        ECE: *mut ::core::ffi::c_double,
        mode: *mut ::core::ffi::c_char,
    );
    fn Eff_Hub_Pot(SCF_iter: ::core::ffi::c_int, OLP0: *mut *mut *mut *mut ::core::ffi::c_double);
    fn Orbital_Moment(mode: *mut ::core::ffi::c_char);
    fn Mixing_DM(
        MD_iter: ::core::ffi::c_int,
        SCF_iter: ::core::ffi::c_int,
        SCF_iter0: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
        ReRhok: *mut *mut *mut ::core::ffi::c_double,
        ImRhok: *mut *mut *mut ::core::ffi::c_double,
        Residual_ReRhok: *mut *mut ::core::ffi::c_double,
        Residual_ImRhok: *mut *mut ::core::ffi::c_double,
        ReVk: *mut ::core::ffi::c_double,
        ImVk: *mut ::core::ffi::c_double,
        ReRhoAtomk: *mut ::core::ffi::c_double,
        ImRhoAtomk: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Mixing_H(
        MD_iter: ::core::ffi::c_int,
        SCF_iter: ::core::ffi::c_int,
        SCF_iter0: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn Get_OneD_HS_Col(
        set_flag: ::core::ffi::c_int,
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        My_NZeros: *mut ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Initial_CntCoes2(
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Opt_Contraction(
        orbitalOpt_iter: ::core::ffi::c_int,
        TotalE: ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
        His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
        His_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
        His_D_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
        His_OrbOpt_Etot: *mut ::core::ffi::c_double,
        OrbOpt_Hessian: *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Contract_Hamiltonian(
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Contract_iHNL(
        iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Divide_Conquer(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Divide_Conquer_LNO(
        mode: *mut ::core::ffi::c_char,
        MD_iter: ::core::ffi::c_int,
        SCF_iter: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Krylov(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn EGAC_DFT(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn xyz2spherical(
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
        xo: ::core::ffi::c_double,
        yo: ::core::ffi::c_double,
        zo: ::core::ffi::c_double,
        S_coordinate: *mut ::core::ffi::c_double,
    );
    fn RestartFileDFT(
        mode: *mut ::core::ffi::c_char,
        MD_iter: ::core::ffi::c_int,
        Uele: *mut ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        etime: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn CWF2W90(
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
    );
    fn Poisson(
        fft_charge_flag: ::core::ffi::c_int,
        ReDenk: *mut ::core::ffi::c_double,
        ImDenk: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn FFT_Density(
        den_flag: ::core::ffi::c_int,
        ReDenk: *mut ::core::ffi::c_double,
        ImDenk: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Poisson_ESM(
        fft_charge_flag: ::core::ffi::c_int,
        ReRhok: *mut ::core::ffi::c_double,
        ImRhok: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Set_Hamiltonian(
        mode: *mut ::core::ffi::c_char,
        MD_iter: ::core::ffi::c_int,
        SCF_iter: ::core::ffi::c_int,
        SCF_iter0: ::core::ffi::c_int,
        TRAN_Poisson_flag2: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
        Cnt_kind: ::core::ffi::c_int,
        H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Total_Energy(
        MD_iter: ::core::ffi::c_int,
        ECE: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Force(
        H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Stress(
        H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Set_OLP_Kin(
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Set_Nonlocal(
        HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Set_CoreHoleMatrix(
        HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Set_XMCD_penalty(
        mode: ::core::ffi::c_int,
        pre_spin_moment: *mut ::core::ffi::c_double,
        SCF_iter: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn Set_ProExpn_VNA(
        HVNA: *mut *mut *mut *mut ::core::ffi::c_double,
        HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA,
    ) -> ::core::ffi::c_double;
    fn Calc_NAO_Cluster(CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double);
    fn Calc_NAO_Krylov(
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Cluster_DFT_Col(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        PDM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        SP_NZeros: *mut ::core::ffi::c_int,
        SP_Atoms: *mut ::core::ffi::c_int,
        EVec1: *mut *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_Col_LNO(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
        TNum_LNOs: ::core::ffi::c_int,
        ko: *mut *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss_LNO: *mut *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        PDM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        SP_NZeros: *mut ::core::ffi::c_int,
        SP_Atoms: *mut ::core::ffi::c_int,
        EVec1: *mut *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_NonCol(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        rHs11: *mut ::core::ffi::c_double,
        rHs12: *mut ::core::ffi::c_double,
        rHs22: *mut ::core::ffi::c_double,
        iHs11: *mut ::core::ffi::c_double,
        iHs12: *mut ::core::ffi::c_double,
        iHs22: *mut ::core::ffi::c_double,
        Ss2: *mut dcomplex,
        Hs2: *mut dcomplex,
        Cs2: *mut dcomplex,
        DM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        EVec1: *mut dcomplex,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Calc_DM_Cluster_non_collinear_ScaLAPACK(
        calc_flag: ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        size_H1: ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        MP: *mut ::core::ffi::c_int,
        n: ::core::ffi::c_int,
        n2: ::core::ffi::c_int,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iDM0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        DM1: *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
        EVec1: *mut dcomplex,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_ON2(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_Col(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ParDM_flag: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_NonCol(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        Hs11: *mut dcomplex,
        Hs22: *mut dcomplex,
        Hs12: *mut dcomplex,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        Ss2: *mut dcomplex,
        Cs2: *mut dcomplex,
        Hs2: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_NonCol_CWF(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        Hs11: *mut dcomplex,
        Hs22: *mut dcomplex,
        Hs12: *mut dcomplex,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        Ss2: *mut dcomplex,
        Cs2: *mut dcomplex,
        Hs2: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
        nkpath: ::core::ffi::c_int,
        n_perk: *mut ::core::ffi::c_int,
        kpath: *mut *mut *mut ::core::ffi::c_double,
        kname: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_Col_CWF(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
        nkpath: ::core::ffi::c_int,
        n_perk: *mut ::core::ffi::c_int,
        kpath: *mut *mut *mut ::core::ffi::c_double,
        kname: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_Col_CWF(
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        PDM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        SP_NZeros: *mut ::core::ffi::c_int,
        SP_Atoms: *mut ::core::ffi::c_int,
        EVec1: *mut *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_NonCol_CWF(
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        rHs11: *mut ::core::ffi::c_double,
        rHs12: *mut ::core::ffi::c_double,
        rHs22: *mut ::core::ffi::c_double,
        iHs11: *mut ::core::ffi::c_double,
        iHs12: *mut ::core::ffi::c_double,
        iHs22: *mut ::core::ffi::c_double,
        Ss2: *mut dcomplex,
        Hs2: *mut dcomplex,
        Cs2: *mut dcomplex,
        DM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        EVec1: *mut dcomplex,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Electric_Polarization_BandCol(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Electric_Polarization_BandNonCol(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        Hs11: *mut dcomplex,
        Hs22: *mut dcomplex,
        Hs12: *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        Ss2: *mut dcomplex,
        Cs2: *mut dcomplex,
        Hs2: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_NonCol_GB(
        SCF_iter: ::core::ffi::c_int,
        koSU: *mut ::core::ffi::c_double,
        koSL: *mut ::core::ffi::c_double,
        SU: *mut *mut dcomplex,
        SL: *mut *mut dcomplex,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn k_inversion(
        i: ::core::ffi::c_int,
        j: ::core::ffi::c_int,
        k: ::core::ffi::c_int,
        mi: ::core::ffi::c_int,
        mj: ::core::ffi::c_int,
        mk: ::core::ffi::c_int,
        ii: *mut ::core::ffi::c_int,
        ij: *mut ::core::ffi::c_int,
        ik: *mut ::core::ffi::c_int,
    );
    fn Band_DFT_kpath(
        nkpath: ::core::ffi::c_int,
        n_perk: *mut ::core::ffi::c_int,
        kpath: *mut *mut *mut ::core::ffi::c_double,
        kname: *mut *mut *mut ::core::ffi::c_char,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Band_DFT_kpath_LNO(
        nkpath: ::core::ffi::c_int,
        n_perk: *mut ::core::ffi::c_int,
        kpath: *mut *mut *mut ::core::ffi::c_double,
        kname: *mut *mut *mut ::core::ffi::c_char,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Band_DFT_MO(
        nkpoint: ::core::ffi::c_int,
        kpoint: *mut *mut ::core::ffi::c_double,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Band_DFT_Dosout(
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Unfolding_Bands(
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn outputfile1(
        f_switch: ::core::ffi::c_int,
        MD_iter: ::core::ffi::c_int,
        orbitalOpt_iter: ::core::ffi::c_int,
        Cnt_Now: ::core::ffi::c_int,
        SCF_iter: ::core::ffi::c_int,
        fname: *mut ::core::ffi::c_char,
        ChemP_e0: *mut ::core::ffi::c_double,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn File_CntCoes(mode: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn Make_Comm_Worlds(
        MPI_Current_Comm_WD: MPI_Comm,
        myid0: ::core::ffi::c_int,
        numprocs0: ::core::ffi::c_int,
        Num_Comm_World: ::core::ffi::c_int,
        myworld1: *mut ::core::ffi::c_int,
        MPI_CommWD: *mut MPI_Comm,
        NPROCS1_ID: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS1_WD: *mut ::core::ffi::c_int,
        Comm_World_StartID: *mut ::core::ffi::c_int,
    );
    fn Set_BLACS_variables(
        MPI_Curret_Comm_WD: MPI_Comm,
        numprocs: ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        nrows: ::core::ffi::c_int,
        ncols: ::core::ffi::c_int,
        np_rows: *mut ::core::ffi::c_int,
        np_cols: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        my_prow: *mut ::core::ffi::c_int,
        my_pcol: *mut ::core::ffi::c_int,
        na_rows: *mut ::core::ffi::c_int,
        na_cols: *mut ::core::ffi::c_int,
        bhandle2: *mut ::core::ffi::c_int,
        ictxt2: *mut ::core::ffi::c_int,
        na_rows_max: *mut ::core::ffi::c_int,
        na_cols_max: *mut ::core::ffi::c_int,
        desc: *mut ::core::ffi::c_int,
    );
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn Calc_OLP_r(option_OLPpo: ::core::ffi::c_int, myid0: ::core::ffi::c_int);
    fn free_OLP_r();
    fn Band_DFT_Col_Optical_ScaLAPACK(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EDM1: *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_NonCol_Optical(
        SCF_iter: ::core::ffi::c_int,
        koS: *mut ::core::ffi::c_double,
        S: *mut *mut dcomplex,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_Optical_ScaLAPACK(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        Cluster_ko: *mut *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        exx: *mut EXX_t,
        exx_CDM: *mut *mut *mut *mut dcomplex,
        Uexx: *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        SP_NZeros: *mut ::core::ffi::c_int,
        SP_Atoms: *mut ::core::ffi::c_int,
        EVec1: *mut *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_double(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_double,
        defval: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn TRAN_Allocate_Cregion(
        mpi_comm_level1: MPI_Comm,
        SpinP_switch: ::core::ffi::c_int,
        atomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
    );
    fn TRAN_Deallocate_Cregion(SpinP_switch: ::core::ffi::c_int);
    fn TRAN_Allocate_Lead_Region(mpi_comm_level1: MPI_Comm);
    fn TRAN_Deallocate_Lead_Region();
    fn TRAN_Deallocate_Electrode_Grid(Ngrid2: ::core::ffi::c_int);
    fn TRAN_DFT(
        comm1: MPI_Comm,
        SucceedReadingDMfile: ::core::ffi::c_int,
        level_stdout: ::core::ffi::c_int,
        iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        Matomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        M2G: *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        F_G2M: *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
        List_YOUSO: *mut ::core::ffi::c_int,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        ChemP_e0: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn TRAN_DFT_Dosout(
        comm1: MPI_Comm,
        level_stdout: ::core::ffi::c_int,
        iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        Matomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        M2G: *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
        List_YOUSO: *mut ::core::ffi::c_int,
        Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
        SpeciesNum: ::core::ffi::c_int,
        filename: *mut ::core::ffi::c_char,
        filepath: *mut ::core::ffi::c_char,
        SucceedReadingDMfile: ::core::ffi::c_int,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn TRAN_Output_Trans_HS(
        comm1: MPI_Comm,
        Solver: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ChemP: ::core::ffi::c_double,
        H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H0: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        SpeciesNum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
        Max_FSNAN: ::core::ffi::c_int,
        ScaleSize: ::core::ffi::c_double,
        F_G2M: *mut ::core::ffi::c_int,
        TCpyCell: ::core::ffi::c_int,
        List_YOUSO: *mut ::core::ffi::c_int,
        filepath: *mut ::core::ffi::c_char,
        filename: *mut ::core::ffi::c_char,
        fname: *mut ::core::ffi::c_char,
    );
    fn TRAN_Add_Density_Lead(
        comm1: MPI_Comm,
        SpinP_switch: ::core::ffi::c_int,
        Ngrid1: ::core::ffi::c_int,
        Ngrid2: ::core::ffi::c_int,
        Ngrid3: ::core::ffi::c_int,
        My_NumGridB_AB: ::core::ffi::c_int,
        Density_Grid_B: *mut *mut ::core::ffi::c_double,
    );
    fn TRAN_Add_ADensity_Lead(
        comm1: MPI_Comm,
        SpinP_switch: ::core::ffi::c_int,
        Ngrid1: ::core::ffi::c_int,
        Ngrid2: ::core::ffi::c_int,
        Ngrid3: ::core::ffi::c_int,
        My_NumGridB_AB: ::core::ffi::c_int,
        ADensity_Grid_B: *mut ::core::ffi::c_double,
    );
    fn TRAN_Poisson(
        ReRhok: *mut ::core::ffi::c_double,
        ImRhok: *mut ::core::ffi::c_double,
        SCF_iter: ::core::ffi::c_int,
        TRAN_SCF_Iter_Band: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn FFT2D_Density(
        den_flag: ::core::ffi::c_int,
        ReRhok: *mut ::core::ffi::c_double,
        ImRhok: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn TRAN_Set_Electrode_Grid(
        comm1: MPI_Comm,
        TRAN_Poisson_flag2: *mut ::core::ffi::c_int,
        Grid_Origin: *mut ::core::ffi::c_double,
        tv: *mut [::core::ffi::c_double; 4],
        Left_tv: *mut [::core::ffi::c_double; 4],
        Right_tv: *mut [::core::ffi::c_double; 4],
        gtv: *mut [::core::ffi::c_double; 4],
        Ngrid1: ::core::ffi::c_int,
        Ngrid2: ::core::ffi::c_int,
        Ngrid3: ::core::ffi::c_int,
    );
    fn TRAN_DFT_NC(
        comm1: MPI_Comm,
        SucceedReadingDMfile: ::core::ffi::c_int,
        level_stdout: ::core::ffi::c_int,
        iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        atomnum: ::core::ffi::c_int,
        Matomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        FNAN: *mut ::core::ffi::c_int,
        natn: *mut *mut ::core::ffi::c_int,
        ncn: *mut *mut ::core::ffi::c_int,
        M2G: *mut ::core::ffi::c_int,
        G2ID: *mut ::core::ffi::c_int,
        F_G2M: *mut ::core::ffi::c_int,
        atv_ijk: *mut *mut ::core::ffi::c_int,
        List_YOUSO: *mut ::core::ffi::c_int,
        koS: *mut ::core::ffi::c_double,
        S: *mut *mut dcomplex,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double,
        Eele0: *mut ::core::ffi::c_double,
        Eele1: *mut ::core::ffi::c_double,
        ChemP_e0: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn TRAN_Allocate_Cregion_NC(
        mpi_comm_level1: MPI_Comm,
        SpinP_switch: ::core::ffi::c_int,
        atomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
    );
    fn TRAN_Deallocate_Cregion_NC(SpinP_switch: ::core::ffi::c_int);
    fn TRAN_Allocate_Lead_Region_NC(mpi_comm_level1: MPI_Comm);
    fn TRAN_Deallocate_Lead_Region_NC();
    fn numroc_(
        n: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        iproc: *mut ::core::ffi::c_int,
        isrcproc: *mut ::core::ffi::c_int,
        nprocs: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Csys2blacs_handle(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn Cblacs_gridinit(
        context: *mut ::core::ffi::c_int,
        order: *mut ::core::ffi::c_char,
        np_row: ::core::ffi::c_int,
        np_col: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn descinit_(
        desc: *mut ::core::ffi::c_int,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        mb: *mut ::core::ffi::c_int,
        nb: *mut ::core::ffi::c_int,
        irsrc: *mut ::core::ffi::c_int,
        icsrc: *mut ::core::ffi::c_int,
        ictxt: *mut ::core::ffi::c_int,
        lld: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn Cfree_blacs_system_handle(ISysCtxt: ::core::ffi::c_int);
    fn Cblacs_gridexit(context: ::core::ffi::c_int);
    fn out_openmx_lpq(
        Cnt_kind: ::core::ffi::c_int,
        Calc_CntOrbital_ON: ::core::ffi::c_int,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    );
    fn Allocate_DM_for_LPQ();
    fn Free_Arrays_DM_for_LPQ();
    fn Band_DFT_Col_DMmu(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        S1: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Band_DFT_NonCol_DMmu(
        SCF_iter: ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        koS: *mut ::core::ffi::c_double,
        EIGEN: *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        Hs11: *mut dcomplex,
        Hs22: *mut dcomplex,
        Hs12: *mut dcomplex,
        EVec1: *mut *mut dcomplex,
        Ss: *mut dcomplex,
        Cs: *mut dcomplex,
        Hs: *mut dcomplex,
        Ss2: *mut dcomplex,
        Cs2: *mut dcomplex,
        Hs2: *mut dcomplex,
        k_op: *mut *mut *mut ::core::ffi::c_int,
        T_k_op: *mut ::core::ffi::c_int,
        T_k_ID: *mut *mut ::core::ffi::c_int,
        T_KGrids1: *mut ::core::ffi::c_double,
        T_KGrids2: *mut ::core::ffi::c_double,
        T_KGrids3: *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        myworld2: ::core::ffi::c_int,
        NPROCS_ID2: *mut ::core::ffi::c_int,
        NPROCS_WD2: *mut ::core::ffi::c_int,
        Comm_World2: *mut ::core::ffi::c_int,
        Comm_World_StartID2: *mut ::core::ffi::c_int,
        MPI_CommWD2: *mut MPI_Comm,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_Col_DMmu(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        myworld1: ::core::ffi::c_int,
        NPROCS_ID1: *mut ::core::ffi::c_int,
        Comm_World1: *mut ::core::ffi::c_int,
        NPROCS_WD1: *mut ::core::ffi::c_int,
        Comm_World_StartID1: *mut ::core::ffi::c_int,
        MPI_CommWD1: *mut MPI_Comm,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        CDM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        SP_NZeros: *mut ::core::ffi::c_int,
        SP_Atoms: *mut ::core::ffi::c_int,
        EVec1: *mut *mut ::core::ffi::c_double,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Cluster_DFT_NonCol_DMmu(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        ko: *mut ::core::ffi::c_double,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        iCDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
        ie2: *mut ::core::ffi::c_int,
        Ss: *mut ::core::ffi::c_double,
        Cs: *mut ::core::ffi::c_double,
        rHs11: *mut ::core::ffi::c_double,
        rHs12: *mut ::core::ffi::c_double,
        rHs22: *mut ::core::ffi::c_double,
        iHs11: *mut ::core::ffi::c_double,
        iHs12: *mut ::core::ffi::c_double,
        iHs22: *mut ::core::ffi::c_double,
        Ss2: *mut dcomplex,
        Hs2: *mut dcomplex,
        Cs2: *mut dcomplex,
        DM1: *mut ::core::ffi::c_double,
        size_H1: ::core::ffi::c_int,
        EVec1: *mut dcomplex,
        Work1: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
pub type EXX_t = EXX_Struct;
#[inline]
unsafe extern "C" fn __bswap_16(mut __bsx: __uint16_t) -> __uint16_t {
    return (__bsx as ::core::ffi::c_int >> 8 as ::core::ffi::c_int & 0xff as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_int & 0xff as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as __uint16_t;
}
#[inline]
unsafe extern "C" fn __bswap_32(mut __bsx: __uint32_t) -> __uint32_t {
    return (__bsx & 0xff000000 as __uint32_t) >> 24 as ::core::ffi::c_int
        | (__bsx & 0xff0000 as __uint32_t) >> 8 as ::core::ffi::c_int
        | (__bsx & 0xff00 as __uint32_t) << 8 as ::core::ffi::c_int
        | (__bsx & 0xff as __uint32_t) << 24 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn __bswap_64(mut __bsx: __uint64_t) -> __uint64_t {
    return ((__bsx as ::core::ffi::c_ulonglong & 0xff00000000000000 as ::core::ffi::c_ulonglong)
        >> 56 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000000000 as ::core::ffi::c_ulonglong)
            >> 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000000000 as ::core::ffi::c_ulonglong)
            >> 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00000000 as ::core::ffi::c_ulonglong)
            >> 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff000000 as ::core::ffi::c_ulonglong)
            << 8 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff0000 as ::core::ffi::c_ulonglong)
            << 24 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff00 as ::core::ffi::c_ulonglong)
            << 40 as ::core::ffi::c_int
        | (__bsx as ::core::ffi::c_ulonglong & 0xff as ::core::ffi::c_ulonglong)
            << 56 as ::core::ffi::c_int) as __uint64_t;
}
#[inline]
unsafe extern "C" fn __uint16_identity(mut __x: __uint16_t) -> __uint16_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint32_identity(mut __x: __uint32_t) -> __uint32_t {
    return __x;
}
#[inline]
unsafe extern "C" fn __uint64_identity(mut __x: __uint64_t) -> __uint64_t {
    return __x;
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn DFT(
    mut MD_iter: ::core::ffi::c_int,
    mut Cnt_Now: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ECE: [::core::ffi::c_double; 20] = [0.; 20];
    let mut Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut pUele: ::core::ffi::c_double = 0.;
    let mut ChemP_e0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Norm1: ::core::ffi::c_double = 0.;
    let mut Norm2: ::core::ffi::c_double = 0.;
    let mut Norm3: ::core::ffi::c_double = 0.;
    let mut Norm4: ::core::ffi::c_double = 0.;
    let mut Norm5: ::core::ffi::c_double = 0.;
    let mut TotalE: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut Cnt_kind: ::core::ffi::c_int = 0;
    let mut Calc_CntOrbital_ON: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut SCF_iter: ::core::ffi::c_int = 0;
    let mut SCF_iter_shift: ::core::ffi::c_int = 0;
    let mut SCF_MAX: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fft_charge_flag: ::core::ffi::c_int = 0;
    let mut M1N: ::core::ffi::c_int = 0;
    let mut orbitalOpt_iter: ::core::ffi::c_int = 0;
    let mut LSCF_iter: ::core::ffi::c_int = 0;
    let mut OrbOpt_end: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut ETemp_controller: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut time8: ::core::ffi::c_double = 0.;
    let mut time9: ::core::ffi::c_double = 0.;
    let mut time10: ::core::ffi::c_double = 0.;
    let mut time11: ::core::ffi::c_double = 0.;
    let mut time12: ::core::ffi::c_double = 0.;
    let mut time13: ::core::ffi::c_double = 0.;
    let mut time14: ::core::ffi::c_double = 0.;
    let mut time15: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut TRAN_Poisson_flag2: ::core::ffi::c_int = 0;
    let mut SucceedReadingDMfile: ::core::ffi::c_int = 0;
    let mut My_SucceedReadingDMfile: ::core::ffi::c_int = 0;
    let mut file_DFTSCF: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".DFTSCF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut file_OrbOpt: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".OrbOpt\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut operate: [::core::ffi::c_char; 200] = [0; 200];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut fp_DFTSCF: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_OrbOpt: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if myid0 == Host_ID && CGlobals::monitoring_memory_usage == 1 as ::core::ffi::c_int {
        'port_c_scope_39041: {
            Get_VSZ2(MD_iter);
        }
    }
    if CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_Col(1 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_NonCol(1 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Band_Col(1 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_Band_NonCol(1 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 4 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_NEGF_NonCol(1 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 12 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_Col_LNO(1 as ::core::ffi::c_int);
    }
    Allocate_Free_GridData(1 as ::core::ffi::c_int);
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        Allocate_Free_OrbOpt(1 as ::core::ffi::c_int);
    }
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
        && Cnt_Now == 1 as ::core::ffi::c_int
        && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_38820: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"             Orbital optimization                      \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"             SCF calculation at MD =%2d                \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    } else if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_38823: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"             SCF calculation at MD =%2d                \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file_DFTSCF as *mut ::core::ffi::c_char,
    );
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file_OrbOpt as *mut ::core::ffi::c_char,
    );
    time3 = 0.0f64;
    time4 = 0.0f64;
    time5 = 0.0f64;
    time6 = 0.0f64;
    time7 = 0.0f64;
    time8 = 0.0f64;
    time10 = 0.0f64;
    time11 = 0.0f64;
    time12 = 0.0f64;
    time13 = 0.0f64;
    time14 = 0.0f64;
    time15 = 0.0f64;
    'port_c_scope_10892: {
        i = 0 as ::core::ffi::c_int;
        while i < 20 as ::core::ffi::c_int {
            ECE[i as usize] = 0.0f64;
            i += 1;
        }
    }
    fft_charge_flag = 0 as ::core::ffi::c_int;
    TRAN_Poisson_flag2 = 0 as ::core::ffi::c_int;
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_38710: {
            printf(
                b"<MD=%2d>  Calculation of the overlap matrix\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
        }
    }
    time1 = Set_OLP_Kin(CGlobals::OLP, CGlobals::H0);
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_38676: {
            printf(
                b"<MD=%2d>  Calculation of the nonlocal matrix\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
        }
    }
    time2 = Set_Nonlocal(CGlobals::HNL, CGlobals::DS_NL);
    if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_38628: {
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_38640: {
                    printf(
                        b"<MD=%2d>  Calculation of the core hole matrix\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MD_iter,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            time2 += Set_CoreHoleMatrix(CGlobals::HCH);
        }
    }
    if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
        'port_c_scope_38585: {
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_38601: {
                    printf(
                        b"<MD=%2d>  Calculation of the VNA projector matrix\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MD_iter,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            time12 = Set_ProExpn_VNA(CGlobals::HVNA, CGlobals::HVNA2, CGlobals::DS_VNA);
        }
    }
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int && Cnt_Now == 1 as ::core::ffi::c_int {
        'port_c_scope_38549: {
            SCF_MAX = CGlobals::orbitalOpt_SCF
                * (CGlobals::orbitalOpt_MD + 1 as ::core::ffi::c_int)
                - 1 as ::core::ffi::c_int;
            CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize] = 1.0e+5f64;
        }
    } else {
        'port_c_scope_38550: {
            SCF_MAX = CGlobals::DFTSCF_loop;
        }
    }
    orbitalOpt_iter = 1 as ::core::ffi::c_int;
    OrbOpt_end = 0 as ::core::ffi::c_int;
    SCF_iter = 0 as ::core::ffi::c_int;
    LSCF_iter = 0 as ::core::ffi::c_int;
    ETemp_controller = 0 as ::core::ffi::c_int;
    SCF_iter_shift = 0 as ::core::ffi::c_int;
    CGlobals::NormRD[0 as ::core::ffi::c_int as usize] = 100.0f64;
    CGlobals::SCF_RENZOKU = -(1 as ::core::ffi::c_int);
    po = 0 as ::core::ffi::c_int;
    pUele = 100.0f64;
    Norm1 = 100.0f64;
    Norm2 = 100.0f64;
    Norm3 = 100.0f64;
    Norm4 = 100.0f64;
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int && MD_iter != 1 as ::core::ffi::c_int {
        File_CntCoes(
            b"read\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    loop {
        'port_c_scope_32956: {
            SCF_iter += 1;
            LSCF_iter += 1;
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_38406: {
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                        && Cnt_Now == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_38415: {
                            printf(
                                b"\n***************** Orbital optimization **************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"    MD=%2d  orbitalOpt_iter=%2d  G-SCF=%2d  L-SCF=%2d  \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                MD_iter,
                                orbitalOpt_iter,
                                SCF_iter,
                                LSCF_iter,
                            );
                            fflush(CGlobals::stdout);
                        }
                    } else {
                        'port_c_scope_38416: {
                            printf(
                                b"\n******************* MD=%2d  SCF=%2d *******************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                MD_iter,
                                SCF_iter,
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                    fflush(CGlobals::stdout);
                }
            }
            if SCF_iter == 1 as ::core::ffi::c_int {
                'port_c_scope_36944: {
                    if MD_iter != 1 as ::core::ffi::c_int {
                        CGlobals::Mixing_weight = CGlobals::Max_Mixing_weight;
                    }
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int
                        || CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                            && Cnt_Now == 1 as ::core::ffi::c_int
                    {
                        Cnt_kind = 0 as ::core::ffi::c_int;
                    } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        Cnt_kind = 1 as ::core::ffi::c_int;
                    } else {
                        Cnt_kind = 0 as ::core::ffi::c_int;
                    }
                    time9 = Set_Aden_Grid();
                    if CGlobals::Solver == 4 as ::core::ffi::c_int {
                        'port_c_scope_38209: {
                            TRAN_Set_Electrode_Grid(
                                CGlobals::mpi_comm_level1,
                                &raw mut TRAN_Poisson_flag2,
                                &raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double,
                                &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                                &raw mut CGlobals::Left_tv as *mut [::core::ffi::c_double; 4],
                                &raw mut CGlobals::Right_tv as *mut [::core::ffi::c_double; 4],
                                &raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4],
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                            );
                            if CGlobals::SpinP_switch < 2 as ::core::ffi::c_int {
                                'port_c_scope_38249: {
                                    TRAN_Allocate_Lead_Region(CGlobals::mpi_comm_level1);
                                    TRAN_Allocate_Cregion(
                                        CGlobals::mpi_comm_level1,
                                        CGlobals::SpinP_switch,
                                        CGlobals::atomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                    );
                                }
                            } else {
                                'port_c_scope_38250: {
                                    TRAN_Allocate_Lead_Region_NC(CGlobals::mpi_comm_level1);
                                    TRAN_Allocate_Cregion_NC(
                                        CGlobals::mpi_comm_level1,
                                        CGlobals::SpinP_switch,
                                        CGlobals::atomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                    );
                                }
                            }
                            TRAN_Add_Density_Lead(
                                CGlobals::mpi_comm_level1,
                                CGlobals::SpinP_switch,
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                                CGlobals::My_NumGridB_AB,
                                CGlobals::Density_Grid_B,
                            );
                            TRAN_Add_ADensity_Lead(
                                CGlobals::mpi_comm_level1,
                                CGlobals::SpinP_switch,
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                                CGlobals::My_NumGridB_AB,
                                CGlobals::ADensity_Grid_B,
                            );
                        }
                    }
                    time10 += Set_Orbitals_Grid(Cnt_kind);
                    if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                        'port_c_scope_38183: {
                            time10 += Set_dOrbitals_Grid(Cnt_kind);
                            CGlobals::Global_Cnt_kind = Cnt_kind;
                        }
                    }
                    SucceedReadingDMfile = 0 as ::core::ffi::c_int;
                    if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int
                        && (CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                            && Cnt_Now != 1 as ::core::ffi::c_int
                            || CGlobals::Cnt_switch == 0 as ::core::ffi::c_int)
                    {
                        'port_c_scope_37977: {
                            My_SucceedReadingDMfile = RestartFileDFT(
                                b"read\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                &raw mut CGlobals::Uele,
                                CGlobals::H,
                                CGlobals::CntH,
                                &raw mut etime,
                            );
                            if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int {
                                time2 = Set_Nonlocal(CGlobals::HNL, CGlobals::DS_NL);
                            }
                            if CGlobals::xmcd_calc == 1 as ::core::ffi::c_int {
                                time2 += Set_XMCD_penalty(
                                    0 as ::core::ffi::c_int,
                                    CGlobals::pre_spin_moment,
                                    SCF_iter,
                                );
                            }
                            time13 += etime;
                            MPI_Barrier(CGlobals::mpi_comm_level1);
                            MPI_Allreduce(
                                &raw mut My_SucceedReadingDMfile as *const ::core::ffi::c_void,
                                &raw mut SucceedReadingDMfile as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_prod as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                CGlobals::mpi_comm_level1,
                            );
                            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                            {
                                'port_c_scope_38034: {
                                    if SucceedReadingDMfile == 1 as ::core::ffi::c_int {
                                        'port_c_scope_38037: {
                                            printf(
                                                b"<Restart>  Found restart files\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            fflush(CGlobals::stdout);
                                        }
                                    } else {
                                        'port_c_scope_38038: {
                                            printf(
                                                b"<Restart>  Could not find restart files\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            fflush(CGlobals::stdout);
                                        }
                                    }
                                }
                            }
                            if SucceedReadingDMfile == 0 as ::core::ffi::c_int {
                                'port_c_scope_37987: {
                                    time9 += Set_Aden_Grid();
                                    if CGlobals::Solver == 4 as ::core::ffi::c_int {
                                        'port_c_scope_37991: {
                                            TRAN_Add_ADensity_Lead(
                                                CGlobals::mpi_comm_level1,
                                                CGlobals::SpinP_switch,
                                                CGlobals::Ngrid1,
                                                CGlobals::Ngrid2,
                                                CGlobals::Ngrid3,
                                                CGlobals::My_NumGridB_AB,
                                                CGlobals::ADensity_Grid_B,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if CGlobals::xmcd_calc == 1 as ::core::ffi::c_int {
                        time2 += Set_XMCD_penalty(
                            0 as ::core::ffi::c_int,
                            CGlobals::pre_spin_moment,
                            SCF_iter,
                        );
                    }
                    if (CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                        || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int)
                        && SCF_iter == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_37616: {
                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_37619: {
                                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_37888: {
                                            time15 += FFT_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_37889: {
                                            time15 += FFT2D_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    }
                                }
                            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                                'port_c_scope_37622: {
                                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_37781: {
                                            time15 += FFT_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT_Density(
                                                2 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_37782: {
                                            time15 += FFT2D_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT2D_Density(
                                                2 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    }
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_37625: {
                                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_37628: {
                                            time15 += FFT_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT_Density(
                                                2 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT_Density(
                                                4 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_37629: {
                                            time15 += FFT2D_Density(
                                                1 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT2D_Density(
                                                2 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            );
                                            time15 += FFT2D_Density(
                                                4 as ::core::ffi::c_int,
                                                *(*CGlobals::ReRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::ImRhok
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        diagonalize_nc_density(CGlobals::Density_Grid_B);
                    }
                    if SucceedReadingDMfile != 0 && CGlobals::Cnt_switch == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_37305: {
                            if CGlobals::core_hole_state_flag != 0
                                && CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37486: {
                                    time4 += Poisson(
                                        2 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                }
                            } else if CGlobals::core_hole_state_flag != 0
                                && CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch != 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37489: {
                                    time4 += Poisson_ESM(
                                        2 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                    CGlobals::ESM_switch = 0 as ::core::ffi::c_int;
                                }
                            } else if CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37492: {
                                    time4 += Poisson(
                                        1 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                }
                            } else if CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch != 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37495: {
                                    time4 += Poisson_ESM(
                                        1 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                }
                            } else {
                                'port_c_scope_37496: {
                                    time4 += TRAN_Poisson(
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                        SCF_iter,
                                        CGlobals::TRAN_SCF_Iter_Band,
                                        SucceedReadingDMfile,
                                    );
                                }
                            }
                            if CGlobals::Correct_Position_flag != 0
                                || CGlobals::Use_of_Collinear_Restart == 1 as ::core::ffi::c_int
                                || CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                    && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                    && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
                                    && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                    && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37414: {
                                    time3 += Set_Hamiltonian(
                                        b"nostdout\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        MD_iter,
                                        LSCF_iter - SCF_iter_shift,
                                        SCF_iter - SCF_iter_shift,
                                        TRAN_Poisson_flag2,
                                        SucceedReadingDMfile,
                                        Cnt_kind,
                                        CGlobals::H0,
                                        CGlobals::HNL,
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::H,
                                    );
                                }
                            }
                        }
                    } else {
                        'port_c_scope_37306: {
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37347: {
                                    time4 += Poisson(
                                        1 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                }
                            } else if CGlobals::Solver != 4 as ::core::ffi::c_int
                                && CGlobals::ESM_switch != 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_37350: {
                                    time4 += Poisson_ESM(
                                        1 as ::core::ffi::c_int,
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                    );
                                }
                            } else if CGlobals::Solver == 4 as ::core::ffi::c_int {
                                'port_c_scope_37353: {
                                    time4 += TRAN_Poisson(
                                        CGlobals::ReVk,
                                        CGlobals::ImVk,
                                        SCF_iter,
                                        CGlobals::TRAN_SCF_Iter_Band,
                                        SucceedReadingDMfile,
                                    );
                                }
                            }
                            time3 += Set_Hamiltonian(
                                b"nostdout\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                LSCF_iter - SCF_iter_shift,
                                SCF_iter - SCF_iter_shift,
                                TRAN_Poisson_flag2,
                                SucceedReadingDMfile,
                                Cnt_kind,
                                CGlobals::H0,
                                CGlobals::HNL,
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::H,
                            );
                        }
                    }
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                        && Cnt_Now == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_37257: {
                            if MD_iter == 1 as ::core::ffi::c_int {
                                Initial_CntCoes2(CGlobals::H, CGlobals::OLP);
                            }
                            Contract_Hamiltonian(
                                CGlobals::H,
                                CGlobals::CntH,
                                CGlobals::OLP,
                                CGlobals::CntOLP,
                            );
                            if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                Contract_iHNL(CGlobals::iHNL, CGlobals::iCntHNL);
                            }
                        }
                    }
                    if CGlobals::MD_switch != 0 as ::core::ffi::c_int
                        && CGlobals::Scf_RestartFromFile != -(1 as ::core::ffi::c_int)
                    {
                        'port_c_scope_37238: {
                            CGlobals::Scf_RestartFromFile = 1 as ::core::ffi::c_int;
                            CGlobals::Use_of_Collinear_Restart = 0 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::Solver == 12 as ::core::ffi::c_int {
                        'port_c_scope_37174: {
                            if SucceedReadingDMfile == 1 as ::core::ffi::c_int {
                                'port_c_scope_37177: {
                                    if SCF_iter == 1 as ::core::ffi::c_int {
                                        LNO(
                                            b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            SCF_iter,
                                            *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                            CGlobals::H,
                                            *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                            } else {
                                'port_c_scope_37178: {
                                    if SCF_iter == 1 as ::core::ffi::c_int {
                                        LNO(
                                            b"guess\0" as *const u8 as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            SCF_iter,
                                            *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                            CGlobals::H,
                                            *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_36945: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int
                        || CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                            && Cnt_Now == 1 as ::core::ffi::c_int
                    {
                        Cnt_kind = 0 as ::core::ffi::c_int;
                    } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        Cnt_kind = 1 as ::core::ffi::c_int;
                    } else {
                        Cnt_kind = 0 as ::core::ffi::c_int;
                    }
                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                        && CGlobals::ESM_switch == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_37055: {
                            time4 += Poisson(fft_charge_flag, CGlobals::ReVk, CGlobals::ImVk);
                        }
                    } else if CGlobals::Solver != 4 as ::core::ffi::c_int
                        && CGlobals::ESM_switch != 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_37058: {
                            time4 += Poisson_ESM(fft_charge_flag, CGlobals::ReVk, CGlobals::ImVk);
                        }
                    } else {
                        'port_c_scope_37059: {
                            time4 += TRAN_Poisson(
                                CGlobals::ReVk,
                                CGlobals::ImVk,
                                SCF_iter,
                                CGlobals::TRAN_SCF_Iter_Band,
                                SucceedReadingDMfile,
                            );
                        }
                    }
                    Eff_Hub_Pot(
                        SCF_iter,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                    if CGlobals::xmcd_calc == 1 as ::core::ffi::c_int {
                        time4 += Set_XMCD_penalty(
                            1 as ::core::ffi::c_int,
                            CGlobals::pre_spin_moment,
                            SCF_iter,
                        );
                    }
                    time3 += Set_Hamiltonian(
                        b"stdout\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        MD_iter,
                        LSCF_iter - SCF_iter_shift,
                        SCF_iter - SCF_iter_shift,
                        TRAN_Poisson_flag2,
                        SucceedReadingDMfile,
                        Cnt_kind,
                        CGlobals::H0,
                        CGlobals::HNL,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::H,
                    );
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                        && Cnt_Now == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_36953: {
                            Contract_Hamiltonian(
                                CGlobals::H,
                                CGlobals::CntH,
                                CGlobals::OLP,
                                CGlobals::CntOLP,
                            );
                            if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                Contract_iHNL(CGlobals::iHNL, CGlobals::iCntHNL);
                            }
                        }
                    }
                }
            }
            if CGlobals::Mixing_switch == 5 as ::core::ffi::c_int
                || CGlobals::Cnt_switch != 1 as ::core::ffi::c_int
                    && SucceedReadingDMfile != 1 as ::core::ffi::c_int
                    && (CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
                        || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int)
                    && LSCF_iter - SCF_iter_shift <= CGlobals::Pulay_SCF / 2 as ::core::ffi::c_int
                    && CGlobals::Solver != 4 as ::core::ffi::c_int
            {
                'port_c_scope_36880: {
                    time6 += Mixing_H(
                        MD_iter,
                        LSCF_iter - SCF_iter_shift,
                        SCF_iter - SCF_iter_shift,
                    );
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] = b"Recursion\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"Cluster\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[2 as ::core::ffi::c_int as usize] =
                b"Band\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[3 as ::core::ffi::c_int as usize] =
                b"NEGF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[4 as ::core::ffi::c_int as usize] =
                b"DC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[5 as ::core::ffi::c_int as usize] =
                b"GDC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[6 as ::core::ffi::c_int as usize] = b"Cluster-DIIS\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            s_vec[7 as ::core::ffi::c_int as usize] =
                b"Krylov\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[8 as ::core::ffi::c_int as usize] = b"Cluster2\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            s_vec[9 as ::core::ffi::c_int as usize] =
                b"EGAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[10 as ::core::ffi::c_int as usize] =
                b"DC-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[11 as ::core::ffi::c_int as usize] = b"Cluster-LNO\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_36749: {
                    printf(
                        b"<%s>  Solving the eigenvalue problem...\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        s_vec[(CGlobals::Solver - 1 as ::core::ffi::c_int) as usize],
                    );
                    fflush(CGlobals::stdout);
                }
            }
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_35064: {
                    match CGlobals::Solver {
                        2 => {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_36586: {
                                    time5 += Cluster_DFT_Col(
                                        b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_col,
                                        CGlobals::H,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::Hs_Re,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::PDM1,
                                        CGlobals::size_H1,
                                        CGlobals::SP_NZeros,
                                        CGlobals::SP_Atoms,
                                        CGlobals::EVec1_Re,
                                        CGlobals::Work1,
                                    );
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_36589: {
                                    time5 += Cluster_DFT_NonCol(
                                        b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_noncol,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::rHs11_Re,
                                        CGlobals::rHs12_Re,
                                        CGlobals::rHs22_Re,
                                        CGlobals::iHs11_Re,
                                        CGlobals::iHs12_Re,
                                        CGlobals::iHs22_Re,
                                        CGlobals::Ss2_Cx,
                                        CGlobals::Hs2_Cx,
                                        CGlobals::Cs2_Cx,
                                        CGlobals::CDM1,
                                        CGlobals::size_H1,
                                        CGlobals::EVec1_NonCol,
                                        CGlobals::Work1,
                                    );
                                }
                            }
                        }
                        3 => {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_36315: {
                                    time5 += Band_DFT_Col(
                                        LSCF_iter,
                                        CGlobals::Kspace_grid1,
                                        CGlobals::Kspace_grid2,
                                        CGlobals::Kspace_grid3,
                                        CGlobals::SpinP_switch,
                                        0 as ::core::ffi::c_int,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::MP,
                                        CGlobals::order_GA,
                                        CGlobals::ko,
                                        CGlobals::koS,
                                        CGlobals::EIGEN_Band,
                                        CGlobals::H1,
                                        CGlobals::S1,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::EVec1_Cx,
                                        CGlobals::Ss_Cx,
                                        CGlobals::Cs_Cx,
                                        CGlobals::Hs_Cx,
                                        CGlobals::k_op,
                                        CGlobals::T_k_op,
                                        CGlobals::T_k_ID,
                                        CGlobals::T_KGrids1,
                                        CGlobals::T_KGrids2,
                                        CGlobals::T_KGrids3,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::myworld2,
                                        CGlobals::NPROCS_ID2,
                                        CGlobals::NPROCS_WD2,
                                        CGlobals::Comm_World2,
                                        CGlobals::Comm_World_StartID2,
                                        CGlobals::MPI_CommWD2,
                                    );
                                }
                            } else {
                                'port_c_scope_36316: {
                                    if CGlobals::GB_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_36319: {
                                            time5 += Band_DFT_NonCol(
                                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::H,
                                                CGlobals::iHNL,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::EDM,
                                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko_noncol,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::Hs11_Cx,
                                                CGlobals::Hs22_Cx,
                                                CGlobals::Hs12_Cx,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::Ss2_Cx,
                                                CGlobals::Cs2_Cx,
                                                CGlobals::Hs2_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    } else if CGlobals::GB_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_36322: {
                                            time5 += Band_DFT_NonCol_GB(
                                                LSCF_iter,
                                                CGlobals::koSU,
                                                CGlobals::koSL,
                                                CGlobals::SU_Band,
                                                CGlobals::SL_Band,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::H,
                                                CGlobals::iHNL,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::EDM,
                                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        4 => {
                            if CGlobals::SpinP_switch < 2 as ::core::ffi::c_int {
                                'port_c_scope_36164: {
                                    time5 += TRAN_DFT(
                                        CGlobals::mpi_comm_level1,
                                        SucceedReadingDMfile,
                                        CGlobals::level_stdout,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::atomnum,
                                        CGlobals::Matomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                        CGlobals::FNAN,
                                        CGlobals::natn,
                                        CGlobals::ncn,
                                        CGlobals::M2G,
                                        CGlobals::G2ID,
                                        CGlobals::F_G2M,
                                        CGlobals::atv_ijk,
                                        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        CGlobals::TRAN_DecMulP,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
                                    );
                                }
                            } else {
                                'port_c_scope_36165: {
                                    time5 += TRAN_DFT_NC(
                                        CGlobals::mpi_comm_level1,
                                        SucceedReadingDMfile,
                                        CGlobals::level_stdout,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::atomnum,
                                        CGlobals::Matomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                        CGlobals::FNAN,
                                        CGlobals::natn,
                                        CGlobals::ncn,
                                        CGlobals::M2G,
                                        CGlobals::G2ID,
                                        CGlobals::F_G2M,
                                        CGlobals::atv_ijk,
                                        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
                                        CGlobals::koS,
                                        CGlobals::S_Band,
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        CGlobals::TRAN_DecMulP,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
                                    );
                                }
                            }
                        }
                        5 => {
                            time5 += Divide_Conquer(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        6 => {}
                        8 => {
                            time5 += Krylov(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        9 => {
                            time5 += Cluster_DFT_ON2(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::SpinP_switch,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        10 => {
                            time5 += EGAC_DFT(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::SpinP_switch,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        11 => {
                            time5 += Divide_Conquer_LNO(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                LSCF_iter,
                                SucceedReadingDMfile,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        12 => {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_35858: {
                                    time5 += Cluster_DFT_Col_LNO(
                                        b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::n,
                                        CGlobals::TNum_LNOs,
                                        CGlobals::ko_col,
                                        CGlobals::H,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_LNO_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::Hs_Re,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::PDM1,
                                        CGlobals::size_H1,
                                        CGlobals::SP_NZeros,
                                        CGlobals::SP_Atoms,
                                        CGlobals::EVec1_Re,
                                        CGlobals::Work1,
                                    );
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_35861: {}
                            }
                        }
                        1 | 7 | _ => {}
                    }
                }
            } else {
                'port_c_scope_35065: {
                    match CGlobals::Solver {
                        2 => {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_35743: {
                                    time5 += Cluster_DFT_Col(
                                        b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_col,
                                        CGlobals::CntH,
                                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::Hs_Re,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::PDM1,
                                        CGlobals::size_H1,
                                        CGlobals::SP_NZeros,
                                        CGlobals::SP_Atoms,
                                        CGlobals::EVec1_Re,
                                        CGlobals::Work1,
                                    );
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_35746: {}
                            }
                        }
                        3 => {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_35452: {
                                    time5 += Band_DFT_Col(
                                        LSCF_iter,
                                        CGlobals::Kspace_grid1,
                                        CGlobals::Kspace_grid2,
                                        CGlobals::Kspace_grid3,
                                        CGlobals::SpinP_switch,
                                        0 as ::core::ffi::c_int,
                                        CGlobals::CntH,
                                        CGlobals::iCntHNL,
                                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::MP,
                                        CGlobals::order_GA,
                                        CGlobals::ko,
                                        CGlobals::koS,
                                        CGlobals::EIGEN_Band,
                                        CGlobals::H1,
                                        CGlobals::S1,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::EVec1_Cx,
                                        CGlobals::Ss_Cx,
                                        CGlobals::Cs_Cx,
                                        CGlobals::Hs_Cx,
                                        CGlobals::k_op,
                                        CGlobals::T_k_op,
                                        CGlobals::T_k_ID,
                                        CGlobals::T_KGrids1,
                                        CGlobals::T_KGrids2,
                                        CGlobals::T_KGrids3,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::myworld2,
                                        CGlobals::NPROCS_ID2,
                                        CGlobals::NPROCS_WD2,
                                        CGlobals::Comm_World2,
                                        CGlobals::Comm_World_StartID2,
                                        CGlobals::MPI_CommWD2,
                                    );
                                }
                            } else {
                                'port_c_scope_35453: {
                                    if CGlobals::GB_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_35456: {
                                            time5 += Band_DFT_NonCol(
                                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::CntH,
                                                CGlobals::iCntHNL,
                                                *CGlobals::CntOLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::EDM,
                                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko_noncol,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::Hs11_Cx,
                                                CGlobals::Hs22_Cx,
                                                CGlobals::Hs12_Cx,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::Ss2_Cx,
                                                CGlobals::Cs2_Cx,
                                                CGlobals::Hs2_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    } else if CGlobals::GB_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_35459: {
                                            time5 += Band_DFT_NonCol_GB(
                                                LSCF_iter,
                                                CGlobals::koSU,
                                                CGlobals::koSL,
                                                CGlobals::SU_Band,
                                                CGlobals::SL_Band,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::CntH,
                                                CGlobals::iCntHNL,
                                                *CGlobals::CntOLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::EDM,
                                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        4 => {
                            if CGlobals::SpinP_switch < 2 as ::core::ffi::c_int {
                                'port_c_scope_35237: {
                                    time5 += TRAN_DFT(
                                        CGlobals::mpi_comm_level1,
                                        SucceedReadingDMfile,
                                        CGlobals::level_stdout,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::atomnum,
                                        CGlobals::Matomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                        CGlobals::FNAN,
                                        CGlobals::natn,
                                        CGlobals::ncn,
                                        CGlobals::M2G,
                                        CGlobals::G2ID,
                                        CGlobals::F_G2M,
                                        CGlobals::atv_ijk,
                                        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        CGlobals::TRAN_DecMulP,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
                                    );
                                }
                            } else {
                                'port_c_scope_35238: {
                                    time5 += TRAN_DFT_NC(
                                        CGlobals::mpi_comm_level1,
                                        SucceedReadingDMfile,
                                        CGlobals::level_stdout,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::atomnum,
                                        CGlobals::Matomnum,
                                        CGlobals::WhatSpecies,
                                        CGlobals::Spe_Total_CNO,
                                        CGlobals::FNAN,
                                        CGlobals::natn,
                                        CGlobals::ncn,
                                        CGlobals::M2G,
                                        CGlobals::G2ID,
                                        CGlobals::F_G2M,
                                        CGlobals::atv_ijk,
                                        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
                                        CGlobals::koS,
                                        CGlobals::S_Band,
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        CGlobals::TRAN_DecMulP,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
                                    );
                                }
                            }
                        }
                        5 => {
                            time5 += Divide_Conquer(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        6 => {}
                        8 => {
                            time5 += Krylov(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        9 => {
                            time5 += Cluster_DFT_ON2(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::SpinP_switch,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        10 => {}
                        11 => {
                            time5 += Divide_Conquer_LNO(
                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                LSCF_iter,
                                SucceedReadingDMfile,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                        1 | 7 | _ => {}
                    }
                }
            }
            CGlobals::Uele_OS0 = Eele0[0 as ::core::ffi::c_int as usize];
            CGlobals::Uele_OS1 = Eele0[1 as ::core::ffi::c_int as usize];
            CGlobals::Uele_IS0 = Eele1[0 as ::core::ffi::c_int as usize];
            CGlobals::Uele_IS1 = Eele1[1 as ::core::ffi::c_int as usize];
            CGlobals::Uele = CGlobals::Uele_IS0 + CGlobals::Uele_IS1;
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                Orbital_Moment(
                    b"non\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                );
            }
            time14 += Mulliken_Charge(
                b"stdout\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
            if CGlobals::Solver == 4 as ::core::ffi::c_int {
                'port_c_scope_34980: {
                    CGlobals::dUele = 1.0f64;
                }
            } else {
                'port_c_scope_34981: {
                    if SCF_iter == 1 as ::core::ffi::c_int {
                        CGlobals::dUele = 1.0f64;
                    } else {
                        CGlobals::dUele = fabs(CGlobals::Uele - pUele);
                    }
                }
            }
            if 2 as ::core::ffi::c_int <= SCF_iter
                && (CGlobals::dUele < CGlobals::SCF_Criterion
                    && CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
                        < 10 as ::core::ffi::c_int as ::core::ffi::c_double
                            * CGlobals::SCF_Criterion
                    && CGlobals::Cnt_switch == 0 as ::core::ffi::c_int
                    || CGlobals::dUele < CGlobals::SCF_Criterion
                        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                        && Cnt_Now != 1 as ::core::ffi::c_int
                    || CGlobals::dUele < CGlobals::SCF_Criterion
                        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                        && Cnt_Now == 1 as ::core::ffi::c_int
                        && OrbOpt_end == 1 as ::core::ffi::c_int)
            {
                po = 1 as ::core::ffi::c_int;
            }
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                && Cnt_Now == 1 as ::core::ffi::c_int
                && OrbOpt_end != 1 as ::core::ffi::c_int
                && (LSCF_iter % CGlobals::orbitalOpt_SCF == 0 as ::core::ffi::c_int
                    || CGlobals::dUele < CGlobals::SCF_Criterion
                        && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 1.0e-7f64)
            {
                'port_c_scope_34745: {
                    if Opt_Contraction(
                        orbitalOpt_iter,
                        0.0f64,
                        CGlobals::H,
                        CGlobals::OLP,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        CGlobals::His_CntCoes,
                        CGlobals::His_D_CntCoes,
                        CGlobals::His_CntCoes_Species,
                        CGlobals::His_D_CntCoes_Species,
                        CGlobals::His_OrbOpt_Etot,
                        CGlobals::OrbOpt_Hessian,
                    ) < CGlobals::orbitalOpt_criterion
                    {
                        'port_c_scope_34822: {
                            SCF_MAX = SCF_iter + CGlobals::orbitalOpt_SCF - 1 as ::core::ffi::c_int;
                            OrbOpt_end = 1 as ::core::ffi::c_int;
                        }
                    }
                    outputfile1(
                        4 as ::core::ffi::c_int,
                        MD_iter,
                        orbitalOpt_iter,
                        0 as ::core::ffi::c_int,
                        SCF_iter,
                        &raw mut file_OrbOpt as *mut ::core::ffi::c_char,
                        &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
                    );
                    orbitalOpt_iter += 1;
                    LSCF_iter = 0 as ::core::ffi::c_int;
                    SCF_iter_shift = 0 as ::core::ffi::c_int;
                    ETemp_controller = 0 as ::core::ffi::c_int;
                    if (CGlobals::orbitalOpt_SCF
                        * (CGlobals::orbitalOpt_MD + 1 as ::core::ffi::c_int)
                        - 1 as ::core::ffi::c_int)
                        < SCF_iter
                    {
                        po = 1 as ::core::ffi::c_int;
                    }
                    if CGlobals::orbitalOpt_MD < orbitalOpt_iter {
                        'port_c_scope_34755: {
                            SCF_MAX = SCF_iter + CGlobals::orbitalOpt_SCF - 1 as ::core::ffi::c_int;
                            OrbOpt_end = 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            if SCF_iter == 1 as ::core::ffi::c_int || LSCF_iter == 0 as ::core::ffi::c_int {
                Calc_CntOrbital_ON = 1 as ::core::ffi::c_int;
            } else {
                Calc_CntOrbital_ON = 0 as ::core::ffi::c_int;
            }
            if CGlobals::Solver != 4 as ::core::ffi::c_int
                && CGlobals::SCF_Control_Temp == 1 as ::core::ffi::c_int
            {
                'port_c_scope_34531: {
                    Norm5 = Norm4;
                    Norm4 = Norm3;
                    Norm3 = Norm2;
                    Norm2 = Norm1;
                    Norm1 = CGlobals::NormRD[0 as ::core::ffi::c_int as usize];
                    tmp = (Norm1 + Norm2 + Norm3 + Norm4 + Norm5) / 5.0f64;
                    tmp0 = sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize]));
                    if 0.01f64 < tmp0
                        && tmp < Norm1
                        && (6 as ::core::ffi::c_int) < LSCF_iter
                        && ETemp_controller == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_34551: {
                            CGlobals::E_Temp = 10.0f64 * CGlobals::Original_E_Temp;
                            CGlobals::n = LSCF_iter - CGlobals::Pulay_SCF + 2 as ::core::ffi::c_int;
                            if 0 as ::core::ffi::c_int <= CGlobals::n && CGlobals::n < LSCF_iter {
                                SCF_iter_shift = CGlobals::n;
                            }
                            ETemp_controller = 1 as ::core::ffi::c_int;
                        }
                    } else if tmp0 <= 0.01f64 && ETemp_controller <= 1 as ::core::ffi::c_int {
                        'port_c_scope_34554: {
                            CGlobals::E_Temp = 1.0f64 * CGlobals::Original_E_Temp;
                            CGlobals::n = LSCF_iter - CGlobals::Pulay_SCF + 2 as ::core::ffi::c_int;
                            if 0 as ::core::ffi::c_int <= CGlobals::n && CGlobals::n < LSCF_iter {
                                SCF_iter_shift = CGlobals::n;
                            }
                            ETemp_controller = 2 as ::core::ffi::c_int;
                        }
                    }
                    CGlobals::Beta = 1.0f64 / kB / CGlobals::E_Temp;
                }
            }
            if SCF_iter == CGlobals::TRAN_SCF_Iter_Band {
                SCF_iter_shift = CGlobals::TRAN_SCF_Iter_Band;
            }
            if CGlobals::Mixing_switch == 0 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 2 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int
            {
                'port_c_scope_33848: {
                    time6 += Mixing_DM(
                        MD_iter,
                        LSCF_iter - SCF_iter_shift,
                        SCF_iter - SCF_iter_shift,
                        SucceedReadingDMfile,
                        CGlobals::ReRhok,
                        CGlobals::ImRhok,
                        CGlobals::Residual_ReRhok,
                        CGlobals::Residual_ImRhok,
                        CGlobals::ReVk,
                        CGlobals::ImVk,
                        CGlobals::ReRhoAtomk,
                        CGlobals::ImRhoAtomk,
                    );
                    time11 += Set_Density_Grid(
                        Cnt_kind,
                        Calc_CntOrbital_ON,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::Density_Grid_B,
                    );
                    if CGlobals::Solver == 4 as ::core::ffi::c_int {
                        'port_c_scope_34428: {
                            TRAN_Add_Density_Lead(
                                CGlobals::mpi_comm_level1,
                                CGlobals::SpinP_switch,
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                                CGlobals::My_NumGridB_AB,
                                CGlobals::Density_Grid_B,
                            );
                        }
                    }
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        diagonalize_nc_density(CGlobals::Density_Grid_B);
                    }
                    fft_charge_flag = 1 as ::core::ffi::c_int;
                }
            } else if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            {
                'port_c_scope_33851: {
                    time11 += Set_Density_Grid(
                        Cnt_kind,
                        Calc_CntOrbital_ON,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::Density_Grid_B,
                    );
                    if CGlobals::Solver == 4 as ::core::ffi::c_int {
                        'port_c_scope_34363: {
                            TRAN_Add_Density_Lead(
                                CGlobals::mpi_comm_level1,
                                CGlobals::SpinP_switch,
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                                CGlobals::My_NumGridB_AB,
                                CGlobals::Density_Grid_B,
                            );
                        }
                    }
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_34036: {
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                            {
                                time15 += FFT_Density(
                                    1 as ::core::ffi::c_int,
                                    *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                );
                            } else {
                                time15 += FFT2D_Density(
                                    1 as ::core::ffi::c_int,
                                    *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                );
                            }
                        }
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_34039: {
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_34198: {
                                    time15 += FFT_Density(
                                        1 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT_Density(
                                        2 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    );
                                }
                            } else {
                                'port_c_scope_34199: {
                                    time15 += FFT2D_Density(
                                        1 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT2D_Density(
                                        2 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    );
                                }
                            }
                        }
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_34042: {
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_34045: {
                                    time15 += FFT_Density(
                                        1 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT_Density(
                                        2 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT_Density(
                                        4 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    );
                                }
                            } else {
                                'port_c_scope_34046: {
                                    time15 += FFT2D_Density(
                                        1 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT2D_Density(
                                        2 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    );
                                    time15 += FFT2D_Density(
                                        4 as ::core::ffi::c_int,
                                        *(*CGlobals::ReRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::ImRhok
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    );
                                }
                            }
                        }
                    }
                    if SCF_iter == 1 as ::core::ffi::c_int {
                        'port_c_scope_33999: {
                            if CGlobals::Solver != 4 as ::core::ffi::c_int
                                || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                            {
                                time15 += FFT_Density(
                                    3 as ::core::ffi::c_int,
                                    CGlobals::ReRhoAtomk,
                                    CGlobals::ImRhoAtomk,
                                );
                            } else {
                                time15 += FFT2D_Density(
                                    3 as ::core::ffi::c_int,
                                    CGlobals::ReRhoAtomk,
                                    CGlobals::ImRhoAtomk,
                                );
                            }
                        }
                    }
                    time6 += Mixing_DM(
                        MD_iter,
                        LSCF_iter - SCF_iter_shift,
                        SCF_iter - SCF_iter_shift,
                        SucceedReadingDMfile,
                        CGlobals::ReRhok,
                        CGlobals::ImRhok,
                        CGlobals::Residual_ReRhok,
                        CGlobals::Residual_ImRhok,
                        CGlobals::ReVk,
                        CGlobals::ImVk,
                        CGlobals::ReRhoAtomk,
                        CGlobals::ImRhoAtomk,
                    );
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        diagonalize_nc_density(CGlobals::Density_Grid_B);
                    }
                    fft_charge_flag = 0 as ::core::ffi::c_int;
                }
            } else if CGlobals::Mixing_switch == 5 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 7 as ::core::ffi::c_int
            {
                'port_c_scope_33854: {
                    time11 += Set_Density_Grid(
                        Cnt_kind,
                        Calc_CntOrbital_ON,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::Density_Grid_B,
                    );
                    if CGlobals::Solver == 4 as ::core::ffi::c_int {
                        'port_c_scope_33897: {
                            TRAN_Add_Density_Lead(
                                CGlobals::mpi_comm_level1,
                                CGlobals::SpinP_switch,
                                CGlobals::Ngrid1,
                                CGlobals::Ngrid2,
                                CGlobals::Ngrid3,
                                CGlobals::My_NumGridB_AB,
                                CGlobals::Density_Grid_B,
                            );
                        }
                    }
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        diagonalize_nc_density(CGlobals::Density_Grid_B);
                    }
                    fft_charge_flag = 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_33855: {
                    printf(
                        b"unknown scf.Mixing.Type\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_33812: {
                    Occupation_Number_LDA_U(
                        SCF_iter,
                        SucceedReadingDMfile,
                        CGlobals::dUele,
                        &raw mut ECE as *mut ::core::ffi::c_double,
                        b"stdout\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                    );
                }
            }
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                'port_c_scope_33428: {
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_33562: {
                            if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                                'port_c_scope_33747: {
                                    printf(
                                        b"<DFT>  Total Spin Moment    (muB) %12.9f   Angles %14.9f  %14.9f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        2.0f64 * CGlobals::Total_SpinS,
                                        CGlobals::Total_SpinAngle0 / PI * 180.0f64,
                                        CGlobals::Total_SpinAngle1 / PI * 180.0f64,
                                    );
                                    fflush(CGlobals::stdout);
                                    printf(
                                        b"<DFT>  Total Orbital Moment (muB) %12.9f   Angles %14.9f  %14.9f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        CGlobals::Total_OrbitalMoment,
                                        CGlobals::Total_OrbitalMomentAngle0 / PI * 180.0f64,
                                        CGlobals::Total_OrbitalMomentAngle1 / PI * 180.0f64,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            x = 2.0f64
                                * CGlobals::Total_SpinS
                                * sin(CGlobals::Total_SpinAngle0)
                                * cos(CGlobals::Total_SpinAngle1);
                            y = 2.0f64
                                * CGlobals::Total_SpinS
                                * sin(CGlobals::Total_SpinAngle0)
                                * sin(CGlobals::Total_SpinAngle1);
                            z = 2.0f64 * CGlobals::Total_SpinS * cos(CGlobals::Total_SpinAngle0);
                            x += CGlobals::Total_OrbitalMoment
                                * sin(CGlobals::Total_OrbitalMomentAngle0)
                                * cos(CGlobals::Total_OrbitalMomentAngle1);
                            y += CGlobals::Total_OrbitalMoment
                                * sin(CGlobals::Total_OrbitalMomentAngle0)
                                * sin(CGlobals::Total_OrbitalMomentAngle1);
                            z += CGlobals::Total_OrbitalMoment
                                * cos(CGlobals::Total_OrbitalMomentAngle0);
                            xyz2spherical(
                                x,
                                y,
                                z,
                                0.0f64,
                                0.0f64,
                                0.0f64,
                                &raw mut S_coordinate as *mut ::core::ffi::c_double,
                            );
                            if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                                'port_c_scope_33596: {
                                    printf(
                                        b"<DFT>  Total Moment         (muB) %12.9f   Angles %14.9f  %14.9f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        S_coordinate[0 as ::core::ffi::c_int as usize],
                                        S_coordinate[1 as ::core::ffi::c_int as usize] / PI
                                            * 180.0f64,
                                        S_coordinate[2 as ::core::ffi::c_int as usize] / PI
                                            * 180.0f64,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_33563: {
                            if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                                'port_c_scope_33566: {
                                    printf(
                                        b"<DFT>  Total Spin Moment (muB) = %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        2.0f64 * CGlobals::Total_SpinS,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                        }
                    }
                    if CGlobals::Mixing_switch == 0 as ::core::ffi::c_int
                        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                    {
                        'port_c_scope_33515: {
                            printf(
                                b"<DFT>  Mixing_weight=%15.12f SCF_RENZOKU=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::Mixing_weight,
                                CGlobals::SCF_RENZOKU,
                            );
                            fflush(CGlobals::stdout);
                        }
                    } else {
                        'port_c_scope_33516: {
                            if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                                'port_c_scope_33519: {
                                    printf(
                                        b"<DFT>  Mixing_weight=%15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Mixing_weight,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                        }
                    }
                    if (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                        'port_c_scope_33433: {
                            printf(
                                b"<DFT>  Uele   =%18.12f  dUele     =%17.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::Uele,
                                CGlobals::dUele,
                            );
                            fflush(CGlobals::stdout);
                            printf(
                                b"<DFT>  NormRD =%18.12f  Criterion =%17.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize])),
                                CGlobals::SCF_Criterion,
                            );
                            fflush(CGlobals::stdout);
                        }
                    } else if 0 as ::core::ffi::c_int == CGlobals::level_stdout {
                        'port_c_scope_33436: {
                            printf(
                                b"<DFT> MD=%4d SCF=%4d   NormRD =%18.12f  Criterion =%17.12f\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                MD_iter,
                                SCF_iter,
                                sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize])),
                                CGlobals::SCF_Criterion,
                            );
                            fflush(CGlobals::stdout);
                        }
                    }
                }
            }
            if CGlobals::Solver == 4 as ::core::ffi::c_int {
                'port_c_scope_33403: {
                    if sqrt(fabs(CGlobals::NormRD[0 as ::core::ffi::c_int as usize]))
                        < CGlobals::SCF_Criterion
                    {
                        'port_c_scope_33406: {
                            po = 1 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            outputfile1(
                1 as ::core::ffi::c_int,
                MD_iter,
                orbitalOpt_iter,
                Cnt_Now,
                SCF_iter,
                &raw mut file_DFTSCF as *mut ::core::ffi::c_char,
                &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
            );
            pUele = CGlobals::Uele;
            if (1 as ::core::ffi::c_int) < MD_iter
                && SucceedReadingDMfile == 1 as ::core::ffi::c_int
                && CGlobals::Scf_RestartFromFile != -(1 as ::core::ffi::c_int)
                && CGlobals::Pulay_SCF == CGlobals::Pulay_SCF_original
                && SCF_iter < CGlobals::Pulay_SCF_original
                && CGlobals::NormRD[0 as ::core::ffi::c_int as usize] < 0.01f64
                && CGlobals::Pulay_SCF_original < SCF_MAX
            {
                'port_c_scope_33332: {
                    CGlobals::Pulay_SCF = SCF_iter + 1 as ::core::ffi::c_int;
                }
            }
            Read_SCF_keywords();
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                SCF_MAX = CGlobals::DFTSCF_loop;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && SCF_iter < SCF_MAX) {
            break;
        }
    }
    if po == 0 as ::core::ffi::c_int {
        CGlobals::scf_convergence_flag = 0 as ::core::ffi::c_int;
    } else {
        CGlobals::scf_convergence_flag = 1 as ::core::ffi::c_int;
    }
    if CGlobals::Solver == 12 as ::core::ffi::c_int {
        'port_c_scope_31123: {
            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                'port_c_scope_31126: {
                    Allocate_Free_Cluster_Col_LNO(2 as ::core::ffi::c_int);
                    Allocate_Free_Cluster_Col(1 as ::core::ffi::c_int);
                    time5 += Cluster_DFT_Col(
                        b"scf\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        1 as ::core::ffi::c_int,
                        CGlobals::SpinP_switch,
                        CGlobals::ko_col,
                        CGlobals::H,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::MP,
                        CGlobals::is2,
                        CGlobals::ie2,
                        CGlobals::Ss_Re,
                        CGlobals::Cs_Re,
                        CGlobals::Hs_Re,
                        CGlobals::CDM1,
                        CGlobals::EDM1,
                        CGlobals::PDM1,
                        CGlobals::size_H1,
                        CGlobals::SP_NZeros,
                        CGlobals::SP_Atoms,
                        CGlobals::EVec1_Re,
                        CGlobals::Work1,
                    );
                    CGlobals::Uele_OS0 = Eele0[0 as ::core::ffi::c_int as usize];
                    CGlobals::Uele_OS1 = Eele0[1 as ::core::ffi::c_int as usize];
                    CGlobals::Uele_IS0 = Eele1[0 as ::core::ffi::c_int as usize];
                    CGlobals::Uele_IS1 = Eele1[1 as ::core::ffi::c_int as usize];
                    CGlobals::Uele = CGlobals::Uele_IS0 + CGlobals::Uele_IS1;
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_31129: {}
            }
        }
    }
    if CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_30818: {
            time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                7 as ::core::ffi::c_int,
                myid0,
                numprocs0,
                CGlobals::size_H1,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::MP,
                CGlobals::n,
                CGlobals::n * 2 as ::core::ffi::c_int,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                CGlobals::ko_noncol,
                CGlobals::CDM1,
                CGlobals::Work1,
                CGlobals::EVec1_NonCol,
            );
            time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                8 as ::core::ffi::c_int,
                myid0,
                numprocs0,
                CGlobals::size_H1,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::MP,
                CGlobals::n,
                CGlobals::n * 2 as ::core::ffi::c_int,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                CGlobals::ko_noncol,
                CGlobals::CDM1,
                CGlobals::Work1,
                CGlobals::EVec1_NonCol,
            );
            time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                9 as ::core::ffi::c_int,
                myid0,
                numprocs0,
                CGlobals::size_H1,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::MP,
                CGlobals::n,
                CGlobals::n * 2 as ::core::ffi::c_int,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                CGlobals::ko_noncol,
                CGlobals::CDM1,
                CGlobals::Work1,
                CGlobals::EVec1_NonCol,
            );
            time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                10 as ::core::ffi::c_int,
                myid0,
                numprocs0,
                CGlobals::size_H1,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::MP,
                CGlobals::n,
                CGlobals::n * 2 as ::core::ffi::c_int,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                CGlobals::ko_noncol,
                CGlobals::CDM1,
                CGlobals::Work1,
                CGlobals::EVec1_NonCol,
            );
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_30825: {
                    time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        11 as ::core::ffi::c_int,
                        myid0,
                        numprocs0,
                        CGlobals::size_H1,
                        CGlobals::is2,
                        CGlobals::ie2,
                        CGlobals::MP,
                        CGlobals::n,
                        CGlobals::n * 2 as ::core::ffi::c_int,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        CGlobals::ko_noncol,
                        CGlobals::CDM1,
                        CGlobals::Work1,
                        CGlobals::EVec1_NonCol,
                    );
                    time5 += Calc_DM_Cluster_non_collinear_ScaLAPACK(
                        12 as ::core::ffi::c_int,
                        myid0,
                        numprocs0,
                        CGlobals::size_H1,
                        CGlobals::is2,
                        CGlobals::ie2,
                        CGlobals::MP,
                        CGlobals::n,
                        CGlobals::n * 2 as ::core::ffi::c_int,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        CGlobals::ko_noncol,
                        CGlobals::CDM1,
                        CGlobals::Work1,
                        CGlobals::EVec1_NonCol,
                    );
                }
            }
        }
    }
    if CGlobals::Polarization_ABC_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_30486: {
            if (CGlobals::Solver == 2 as ::core::ffi::c_int
                || CGlobals::Solver == 3 as ::core::ffi::c_int)
                && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
            {
                'port_c_scope_30489: {
                    time5 += Electric_Polarization_BandCol(
                        LSCF_iter,
                        CGlobals::Kspace_grid1,
                        CGlobals::Kspace_grid2,
                        CGlobals::Kspace_grid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::MP,
                        CGlobals::order_GA,
                        CGlobals::ko,
                        CGlobals::koS,
                        CGlobals::EIGEN_Band,
                        CGlobals::H1,
                        CGlobals::S1,
                        CGlobals::CDM1,
                        CGlobals::EDM1,
                        CGlobals::Ss_Cx,
                        CGlobals::Cs_Cx,
                        CGlobals::Hs_Cx,
                        CGlobals::k_op,
                        CGlobals::T_k_op,
                        CGlobals::T_k_ID,
                        CGlobals::T_KGrids1,
                        CGlobals::T_KGrids2,
                        CGlobals::T_KGrids3,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::myworld2,
                        CGlobals::NPROCS_ID2,
                        CGlobals::NPROCS_WD2,
                        CGlobals::Comm_World2,
                        CGlobals::Comm_World_StartID2,
                        CGlobals::MPI_CommWD2,
                    );
                }
            } else if (CGlobals::Solver == 2 as ::core::ffi::c_int
                || CGlobals::Solver == 3 as ::core::ffi::c_int)
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
            {
                'port_c_scope_30492: {
                    time5 += Electric_Polarization_BandNonCol(
                        LSCF_iter,
                        CGlobals::Kspace_grid1,
                        CGlobals::Kspace_grid2,
                        CGlobals::Kspace_grid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::MP,
                        CGlobals::order_GA,
                        CGlobals::ko_noncol,
                        CGlobals::koS,
                        CGlobals::EIGEN_Band,
                        CGlobals::H1,
                        CGlobals::Hs11_Cx,
                        CGlobals::Hs22_Cx,
                        CGlobals::Hs12_Cx,
                        CGlobals::Ss_Cx,
                        CGlobals::Cs_Cx,
                        CGlobals::Hs_Cx,
                        CGlobals::Ss2_Cx,
                        CGlobals::Cs2_Cx,
                        CGlobals::Hs2_Cx,
                        CGlobals::k_op,
                        CGlobals::T_k_op,
                        CGlobals::T_k_ID,
                        CGlobals::T_KGrids1,
                        CGlobals::T_KGrids2,
                        CGlobals::T_KGrids3,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::myworld2,
                        CGlobals::NPROCS_ID2,
                        CGlobals::NPROCS_WD2,
                        CGlobals::Comm_World2,
                        CGlobals::Comm_World_StartID2,
                        CGlobals::MPI_CommWD2,
                    );
                }
            }
        }
    }
    if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
        'port_c_scope_29989: {
            time5 += Calc_optical_conductivities_dielectric_functions(
                myid0,
                CGlobals::ko_col,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::ko,
                CGlobals::koS,
                CGlobals::EIGEN_Band,
                CGlobals::S1,
                CGlobals::H1,
                CGlobals::CDM1,
                CGlobals::H_Band_Col,
                CGlobals::S_Band,
                CGlobals::EDM1,
                CGlobals::myworld1,
                CGlobals::myworld2,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World2,
                CGlobals::Comm_World_StartID2,
                CGlobals::MPI_CommWD2,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::size_H1,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
                CGlobals::EVec1_Re,
                CGlobals::Work1,
                CGlobals::Ss_Re,
                CGlobals::Cs_Re,
                CGlobals::Hs_Re,
                CGlobals::Ss_Cx,
                CGlobals::Cs_Cx,
                CGlobals::Hs_Cx,
            );
        }
    }
    if CGlobals::LNAO_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_29968: {
            Calc_LNAO(
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::H,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
            );
        }
    }
    if CGlobals::LNBO_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_29946: {
            Calc_LNBO(
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::H,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
            );
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int {
        'port_c_scope_28762: {
            if CGlobals::Solver == 2 as ::core::ffi::c_int
                && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
            {
                'port_c_scope_28790: {
                    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
                        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
                    {
                        'port_c_scope_29830: {
                            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                            {
                                'port_c_scope_29905: {
                                    printf(
                                        b"\n<DFT>  Calculation of MO-type guiding functions for CWFs\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            time5 += Cluster_DFT_Col(
                                b"ParDM\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                2 as ::core::ffi::c_int,
                                CGlobals::SpinP_switch,
                                CGlobals::ko_col,
                                CGlobals::H,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                CGlobals::myworld1,
                                CGlobals::NPROCS_ID1,
                                CGlobals::Comm_World1,
                                CGlobals::NPROCS_WD1,
                                CGlobals::Comm_World_StartID1,
                                CGlobals::MPI_CommWD1,
                                CGlobals::MP,
                                CGlobals::is2,
                                CGlobals::ie2,
                                CGlobals::Ss_Re,
                                CGlobals::Cs_Re,
                                CGlobals::Hs_Re,
                                CGlobals::CDM1,
                                CGlobals::EDM1,
                                CGlobals::PDM1,
                                CGlobals::size_H1,
                                CGlobals::SP_NZeros,
                                CGlobals::SP_Atoms,
                                CGlobals::EVec1_Re,
                                CGlobals::Work1,
                            );
                        }
                    }
                    time5 += Cluster_DFT_Col_CWF(
                        LSCF_iter,
                        CGlobals::SpinP_switch,
                        CGlobals::ko_col,
                        CGlobals::H,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::MP,
                        CGlobals::is2,
                        CGlobals::ie2,
                        CGlobals::Ss_Re,
                        CGlobals::Cs_Re,
                        CGlobals::Hs_Re,
                        CGlobals::CDM1,
                        CGlobals::EDM1,
                        CGlobals::PDM1,
                        CGlobals::size_H1,
                        CGlobals::SP_NZeros,
                        CGlobals::SP_Atoms,
                        CGlobals::EVec1_Re,
                        CGlobals::Work1,
                    );
                }
            } else if CGlobals::Solver == 3 as ::core::ffi::c_int
                && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
            {
                'port_c_scope_28793: {
                    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
                        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
                    {
                        'port_c_scope_29538: {
                            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                            {
                                'port_c_scope_29688: {
                                    printf(
                                        b"\n<DFT>  Calculation of MO-type guiding functions for CWFs\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            time5 += Band_DFT_Col(
                                LSCF_iter,
                                CGlobals::Kspace_grid1,
                                CGlobals::Kspace_grid2,
                                CGlobals::Kspace_grid3,
                                CGlobals::SpinP_switch,
                                1 as ::core::ffi::c_int,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                CGlobals::MP,
                                CGlobals::order_GA,
                                CGlobals::ko,
                                CGlobals::koS,
                                CGlobals::EIGEN_Band,
                                CGlobals::H1,
                                CGlobals::S1,
                                CGlobals::CDM1,
                                CGlobals::EDM1,
                                CGlobals::EVec1_Cx,
                                CGlobals::Ss_Cx,
                                CGlobals::Cs_Cx,
                                CGlobals::Hs_Cx,
                                CGlobals::k_op,
                                CGlobals::T_k_op,
                                CGlobals::T_k_ID,
                                CGlobals::T_KGrids1,
                                CGlobals::T_KGrids2,
                                CGlobals::T_KGrids3,
                                CGlobals::myworld1,
                                CGlobals::NPROCS_ID1,
                                CGlobals::Comm_World1,
                                CGlobals::NPROCS_WD1,
                                CGlobals::Comm_World_StartID1,
                                CGlobals::MPI_CommWD1,
                                CGlobals::myworld2,
                                CGlobals::NPROCS_ID2,
                                CGlobals::NPROCS_WD2,
                                CGlobals::Comm_World2,
                                CGlobals::Comm_World_StartID2,
                                CGlobals::MPI_CommWD2,
                            );
                        }
                    }
                    time5 += Band_DFT_Col_CWF(
                        LSCF_iter,
                        CGlobals::CWF_Kgrid1,
                        CGlobals::CWF_Kgrid2,
                        CGlobals::CWF_Kgrid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::MP,
                        CGlobals::order_GA,
                        CGlobals::ko,
                        CGlobals::koS,
                        CGlobals::EIGEN_Band,
                        CGlobals::H1,
                        CGlobals::S1,
                        CGlobals::CDM1,
                        CGlobals::EDM1,
                        CGlobals::EVec1_Cx,
                        CGlobals::Ss_Cx,
                        CGlobals::Cs_Cx,
                        CGlobals::Hs_Cx,
                        CGlobals::k_op,
                        CGlobals::T_k_op,
                        CGlobals::T_k_ID,
                        CGlobals::T_KGrids1,
                        CGlobals::T_KGrids2,
                        CGlobals::T_KGrids3,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::myworld2,
                        CGlobals::NPROCS_ID2,
                        CGlobals::NPROCS_WD2,
                        CGlobals::Comm_World2,
                        CGlobals::Comm_World_StartID2,
                        CGlobals::MPI_CommWD2,
                        CGlobals::Band_Nkpath,
                        CGlobals::Band_N_perpath,
                        CGlobals::Band_kpath,
                        CGlobals::Band_kname,
                    );
                }
            } else if CGlobals::Solver == 2 as ::core::ffi::c_int
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
            {
                'port_c_scope_28796: {
                    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
                        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
                    {
                        'port_c_scope_29268: {
                            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                            {
                                'port_c_scope_29342: {
                                    printf(
                                        b"\n<DFT>  Calculation of MO-type guiding functions for CWFs\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            time5 += Cluster_DFT_NonCol(
                                b"ParDM\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::SpinP_switch,
                                CGlobals::ko_noncol,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                CGlobals::MP,
                                CGlobals::is2,
                                CGlobals::ie2,
                                CGlobals::Ss_Re,
                                CGlobals::Cs_Re,
                                CGlobals::rHs11_Re,
                                CGlobals::rHs12_Re,
                                CGlobals::rHs22_Re,
                                CGlobals::iHs11_Re,
                                CGlobals::iHs12_Re,
                                CGlobals::iHs22_Re,
                                CGlobals::Ss2_Cx,
                                CGlobals::Hs2_Cx,
                                CGlobals::Cs2_Cx,
                                CGlobals::CDM1,
                                CGlobals::size_H1,
                                CGlobals::EVec1_NonCol,
                                CGlobals::Work1,
                            );
                        }
                    }
                    time5 += Cluster_DFT_NonCol_CWF(
                        LSCF_iter,
                        CGlobals::SpinP_switch,
                        CGlobals::ko_noncol,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::MP,
                        CGlobals::is2,
                        CGlobals::ie2,
                        CGlobals::Ss_Re,
                        CGlobals::Cs_Re,
                        CGlobals::rHs11_Re,
                        CGlobals::rHs12_Re,
                        CGlobals::rHs22_Re,
                        CGlobals::iHs11_Re,
                        CGlobals::iHs12_Re,
                        CGlobals::iHs22_Re,
                        CGlobals::Ss2_Cx,
                        CGlobals::Hs2_Cx,
                        CGlobals::Cs2_Cx,
                        CGlobals::CDM1,
                        CGlobals::size_H1,
                        CGlobals::EVec1_NonCol,
                        CGlobals::Work1,
                    );
                }
            } else if CGlobals::Solver == 3 as ::core::ffi::c_int
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
            {
                'port_c_scope_28799: {
                    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
                        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
                    {
                        'port_c_scope_28968: {
                            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                            {
                                'port_c_scope_29129: {
                                    printf(
                                        b"\n<DFT>  Calculation of MO-type guiding functions for CWFs\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    fflush(CGlobals::stdout);
                                }
                            }
                            time5 += Band_DFT_NonCol(
                                b"ParDM\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::Kspace_grid1,
                                CGlobals::Kspace_grid2,
                                CGlobals::Kspace_grid3,
                                CGlobals::SpinP_switch,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                                CGlobals::MP,
                                CGlobals::order_GA,
                                CGlobals::ko_noncol,
                                CGlobals::koS,
                                CGlobals::EIGEN_Band,
                                CGlobals::H1,
                                CGlobals::Hs11_Cx,
                                CGlobals::Hs22_Cx,
                                CGlobals::Hs12_Cx,
                                CGlobals::EVec1_Cx,
                                CGlobals::Ss_Cx,
                                CGlobals::Cs_Cx,
                                CGlobals::Hs_Cx,
                                CGlobals::Ss2_Cx,
                                CGlobals::Cs2_Cx,
                                CGlobals::Hs2_Cx,
                                CGlobals::k_op,
                                CGlobals::T_k_op,
                                CGlobals::T_k_ID,
                                CGlobals::T_KGrids1,
                                CGlobals::T_KGrids2,
                                CGlobals::T_KGrids3,
                                CGlobals::myworld1,
                                CGlobals::NPROCS_ID1,
                                CGlobals::Comm_World1,
                                CGlobals::NPROCS_WD1,
                                CGlobals::Comm_World_StartID1,
                                CGlobals::MPI_CommWD1,
                                CGlobals::myworld2,
                                CGlobals::NPROCS_ID2,
                                CGlobals::NPROCS_WD2,
                                CGlobals::Comm_World2,
                                CGlobals::Comm_World_StartID2,
                                CGlobals::MPI_CommWD2,
                            );
                        }
                    }
                    time5 += Band_DFT_NonCol_CWF(
                        LSCF_iter,
                        CGlobals::Kspace_grid1,
                        CGlobals::Kspace_grid2,
                        CGlobals::Kspace_grid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                        CGlobals::MP,
                        CGlobals::order_GA,
                        CGlobals::ko_noncol,
                        CGlobals::koS,
                        CGlobals::EIGEN_Band,
                        CGlobals::H1,
                        CGlobals::Hs11_Cx,
                        CGlobals::Hs22_Cx,
                        CGlobals::Hs12_Cx,
                        CGlobals::EVec1_Cx,
                        CGlobals::Ss_Cx,
                        CGlobals::Cs_Cx,
                        CGlobals::Hs_Cx,
                        CGlobals::Ss2_Cx,
                        CGlobals::Cs2_Cx,
                        CGlobals::Hs2_Cx,
                        CGlobals::k_op,
                        CGlobals::T_k_op,
                        CGlobals::T_k_ID,
                        CGlobals::T_KGrids1,
                        CGlobals::T_KGrids2,
                        CGlobals::T_KGrids3,
                        CGlobals::myworld1,
                        CGlobals::NPROCS_ID1,
                        CGlobals::Comm_World1,
                        CGlobals::NPROCS_WD1,
                        CGlobals::Comm_World_StartID1,
                        CGlobals::MPI_CommWD1,
                        CGlobals::myworld2,
                        CGlobals::NPROCS_ID2,
                        CGlobals::NPROCS_WD2,
                        CGlobals::Comm_World2,
                        CGlobals::Comm_World_StartID2,
                        CGlobals::MPI_CommWD2,
                        CGlobals::Band_Nkpath,
                        CGlobals::Band_N_perpath,
                        CGlobals::Band_kpath,
                        CGlobals::Band_kname,
                    );
                }
            }
            if CGlobals::cwf2w90_output_flag != 0 {
                'port_c_scope_28766: {
                    CWF2W90(
                        CGlobals::k_op,
                        CGlobals::T_k_op,
                        CGlobals::T_k_ID,
                        CGlobals::T_KGrids1,
                        CGlobals::T_KGrids2,
                        CGlobals::T_KGrids3,
                        CGlobals::MP,
                        CGlobals::order_GA,
                    );
                }
            }
        }
    }
    TRAN_Output_Trans_HS(
        CGlobals::mpi_comm_level1,
        CGlobals::Solver,
        CGlobals::SpinP_switch,
        CGlobals::ChemP,
        CGlobals::H,
        CGlobals::iHNL,
        CGlobals::OLP,
        CGlobals::H0,
        CGlobals::atomnum,
        CGlobals::SpeciesNum,
        CGlobals::WhatSpecies,
        CGlobals::Spe_Total_CNO,
        CGlobals::FNAN,
        CGlobals::natn,
        CGlobals::ncn,
        CGlobals::G2ID,
        CGlobals::atv_ijk,
        CGlobals::Max_FSNAN,
        CGlobals::ScaleSize,
        CGlobals::F_G2M,
        CGlobals::TCpyCell,
        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        b"tranb\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        File_CntCoes(
            b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        Orbital_Moment(
            b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
    }
    time14 += Mulliken_Charge(
        b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_28606: {
            Occupation_Number_LDA_U(
                SCF_iter,
                SucceedReadingDMfile,
                CGlobals::dUele,
                &raw mut ECE as *mut ::core::ffi::c_double,
                b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::NBO_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_28572: {
            if CGlobals::Solver == 2 as ::core::ffi::c_int {
                'port_c_scope_28575: {
                    Calc_NAO_Cluster(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize));
                }
            } else {
                'port_c_scope_28576: {
                    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                        'port_c_scope_28579: {
                            printf(
                                b"# NBO ERROR: Please check combination of calc. types of SCF and NAO\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    if CGlobals::NBO_switch == 2 as ::core::ffi::c_int {
        'port_c_scope_28530: {
            if CGlobals::Solver == 8 as ::core::ffi::c_int {
                'port_c_scope_28533: {
                    Calc_NAO_Krylov(
                        CGlobals::H,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            } else {
                'port_c_scope_28534: {
                    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                        'port_c_scope_28537: {
                            printf(
                                b"# NBO ERROR: Please check combination of calc. types of SCF and NAO\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    if CGlobals::Band_disp_switch == 1 as ::core::ffi::c_int
        && CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int
        && CGlobals::LNO_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_28461: {
            LNO(
                b"scf\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                SCF_iter,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::H,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
            );
            Band_DFT_kpath_LNO(
                CGlobals::Band_Nkpath,
                CGlobals::Band_N_perpath,
                CGlobals::Band_kpath,
                CGlobals::Band_kname,
                CGlobals::SpinP_switch,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
            );
        }
    }
    if CGlobals::Band_disp_switch == 1 as ::core::ffi::c_int
        && CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int
    {
        'port_c_scope_28386: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_28389: {
                    Band_DFT_kpath(
                        CGlobals::Band_Nkpath,
                        CGlobals::Band_N_perpath,
                        CGlobals::Band_kpath,
                        CGlobals::Band_kname,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            } else {
                'port_c_scope_28390: {
                    Band_DFT_kpath(
                        CGlobals::Band_Nkpath,
                        CGlobals::Band_N_perpath,
                        CGlobals::Band_kpath,
                        CGlobals::Band_kname,
                        CGlobals::SpinP_switch,
                        CGlobals::CntH,
                        CGlobals::iCntHNL,
                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    }
    if CGlobals::Dos_fileout != 0 || CGlobals::DosGauss_fileout != 0 {
        'port_c_scope_27649: {
            if CGlobals::Solver == 2 as ::core::ffi::c_int
                && (CGlobals::Dos_Kgrid[0 as ::core::ffi::c_int as usize]
                    == 1 as ::core::ffi::c_int
                    && CGlobals::Dos_Kgrid[1 as ::core::ffi::c_int as usize]
                        == 1 as ::core::ffi::c_int
                    && CGlobals::Dos_Kgrid[2 as ::core::ffi::c_int as usize]
                        == 1 as ::core::ffi::c_int)
            {
                'port_c_scope_27652: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_28107: {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_28196: {
                                    time5 += Cluster_DFT_Col(
                                        b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_col,
                                        CGlobals::H,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::Hs_Re,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::PDM1,
                                        CGlobals::size_H1,
                                        CGlobals::SP_NZeros,
                                        CGlobals::SP_Atoms,
                                        CGlobals::EVec1_Re,
                                        CGlobals::Work1,
                                    );
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_28199: {
                                    time5 += Cluster_DFT_NonCol(
                                        b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_noncol,
                                        CGlobals::H,
                                        CGlobals::iHNL,
                                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::rHs11_Re,
                                        CGlobals::rHs12_Re,
                                        CGlobals::rHs22_Re,
                                        CGlobals::iHs11_Re,
                                        CGlobals::iHs12_Re,
                                        CGlobals::iHs22_Re,
                                        CGlobals::Ss2_Cx,
                                        CGlobals::Hs2_Cx,
                                        CGlobals::Cs2_Cx,
                                        CGlobals::CDM1,
                                        CGlobals::size_H1,
                                        CGlobals::EVec1_NonCol,
                                        CGlobals::Work1,
                                    );
                                }
                            }
                        }
                    } else {
                        'port_c_scope_28108: {
                            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                'port_c_scope_28111: {
                                    time5 += Cluster_DFT_Col(
                                        b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        LSCF_iter,
                                        CGlobals::SpinP_switch,
                                        CGlobals::ko_col,
                                        CGlobals::CntH,
                                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                        CGlobals::EDM,
                                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                                        CGlobals::myworld1,
                                        CGlobals::NPROCS_ID1,
                                        CGlobals::Comm_World1,
                                        CGlobals::NPROCS_WD1,
                                        CGlobals::Comm_World_StartID1,
                                        CGlobals::MPI_CommWD1,
                                        CGlobals::MP,
                                        CGlobals::is2,
                                        CGlobals::ie2,
                                        CGlobals::Ss_Re,
                                        CGlobals::Cs_Re,
                                        CGlobals::Hs_Re,
                                        CGlobals::CDM1,
                                        CGlobals::EDM1,
                                        CGlobals::PDM1,
                                        CGlobals::size_H1,
                                        CGlobals::SP_NZeros,
                                        CGlobals::SP_Atoms,
                                        CGlobals::EVec1_Re,
                                        CGlobals::Work1,
                                    );
                                }
                            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                'port_c_scope_28114: {}
                            }
                        }
                    }
                }
            } else if CGlobals::Solver == 3 as ::core::ffi::c_int
                || CGlobals::Solver == 2 as ::core::ffi::c_int
                    && !(CGlobals::Dos_Kgrid[0 as ::core::ffi::c_int as usize]
                        == 1 as ::core::ffi::c_int
                        && CGlobals::Dos_Kgrid[1 as ::core::ffi::c_int as usize]
                            == 1 as ::core::ffi::c_int
                        && CGlobals::Dos_Kgrid[2 as ::core::ffi::c_int as usize]
                            == 1 as ::core::ffi::c_int)
            {
                'port_c_scope_27655: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_27994: {
                            Band_DFT_Dosout(
                                CGlobals::Dos_Kgrid[0 as ::core::ffi::c_int as usize],
                                CGlobals::Dos_Kgrid[1 as ::core::ffi::c_int as usize],
                                CGlobals::Dos_Kgrid[2 as ::core::ffi::c_int as usize],
                                CGlobals::SpinP_switch,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                            );
                        }
                    } else {
                        'port_c_scope_27995: {
                            Band_DFT_Dosout(
                                CGlobals::Dos_Kgrid[0 as ::core::ffi::c_int as usize],
                                CGlobals::Dos_Kgrid[1 as ::core::ffi::c_int as usize],
                                CGlobals::Dos_Kgrid[2 as ::core::ffi::c_int as usize],
                                CGlobals::SpinP_switch,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                            );
                        }
                    }
                }
            } else if CGlobals::Solver == 4 as ::core::ffi::c_int {
                'port_c_scope_27658: {
                    TRAN_DFT_Dosout(
                        CGlobals::mpi_comm_level1,
                        CGlobals::level_stdout,
                        LSCF_iter,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::atomnum,
                        CGlobals::Matomnum,
                        CGlobals::WhatSpecies,
                        CGlobals::Spe_Total_CNO,
                        CGlobals::FNAN,
                        CGlobals::natn,
                        CGlobals::ncn,
                        CGlobals::M2G,
                        CGlobals::G2ID,
                        CGlobals::atv_ijk,
                        &raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int,
                        CGlobals::Spe_Num_CBasis,
                        CGlobals::SpeciesNum,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        SucceedReadingDMfile,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                    );
                }
            } else if CGlobals::Solver == 5 as ::core::ffi::c_int {
                'port_c_scope_27661: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_27823: {
                            time5 += Divide_Conquer(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    } else {
                        'port_c_scope_27824: {
                            time5 += Divide_Conquer(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    }
                }
            } else if CGlobals::Solver == 8 as ::core::ffi::c_int {
                'port_c_scope_27664: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_27750: {
                            time5 += Krylov(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    } else {
                        'port_c_scope_27751: {
                            time5 += Krylov(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                LSCF_iter,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    }
                }
            } else if CGlobals::Solver == 11 as ::core::ffi::c_int {
                'port_c_scope_27667: {
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_27670: {
                            time5 += Divide_Conquer_LNO(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                LSCF_iter,
                                SucceedReadingDMfile,
                                CGlobals::H,
                                CGlobals::iHNL,
                                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    } else {
                        'port_c_scope_27671: {
                            time5 += Divide_Conquer_LNO(
                                b"dos\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                MD_iter,
                                LSCF_iter,
                                SucceedReadingDMfile,
                                CGlobals::CntH,
                                CGlobals::iCntHNL,
                                *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                                CGlobals::EDM,
                                &raw mut Eele0 as *mut ::core::ffi::c_double,
                                &raw mut Eele1 as *mut ::core::ffi::c_double,
                            );
                        }
                    }
                }
            }
        }
    }
    if CGlobals::Scf_RestartToFile != 0 && CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_27613: {
            RestartFileDFT(
                b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                MD_iter,
                &raw mut CGlobals::Uele,
                CGlobals::H,
                CGlobals::CntH,
                &raw mut etime,
            );
            time13 += etime;
            MPI_Barrier(CGlobals::mpi_comm_level1);
        }
    }
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_27589: {
            printf(
                b"<MD=%2d>  Force calculation\n\0" as *const u8 as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int && Cnt_Now == 1 as ::core::ffi::c_int {
        time10 += Set_Orbitals_Grid(1 as ::core::ffi::c_int);
    }
    if CGlobals::Solver != 12 as ::core::ffi::c_int {
        time11 += Set_Density_Grid(
            1 as ::core::ffi::c_int,
            0 as ::core::ffi::c_int,
            *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
            CGlobals::Density_Grid_B,
        );
    }
    if CGlobals::Solver == 4 as ::core::ffi::c_int {
        'port_c_scope_27517: {
            TRAN_Add_Density_Lead(
                CGlobals::mpi_comm_level1,
                CGlobals::SpinP_switch,
                CGlobals::Ngrid1,
                CGlobals::Ngrid2,
                CGlobals::Ngrid3,
                CGlobals::My_NumGridB_AB,
                CGlobals::Density_Grid_B,
            );
        }
    }
    if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
        || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
    {
        'port_c_scope_27136: {
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_27176: {
                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                    {
                        time15 += FFT_Density(
                            1 as ::core::ffi::c_int,
                            *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                    } else {
                        time15 += FFT2D_Density(
                            1 as ::core::ffi::c_int,
                            *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                    }
                }
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_27179: {
                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_27344: {
                            time15 += FFT_Density(
                                1 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT_Density(
                                2 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                            );
                        }
                    } else {
                        'port_c_scope_27345: {
                            time15 += FFT2D_Density(
                                1 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT2D_Density(
                                2 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                            );
                        }
                    }
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_27182: {
                    if CGlobals::Solver != 4 as ::core::ffi::c_int
                        || TRAN_Poisson_flag2 == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_27185: {
                            time15 += FFT_Density(
                                1 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT_Density(
                                2 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT_Density(
                                4 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                            );
                        }
                    } else {
                        'port_c_scope_27186: {
                            time15 += FFT2D_Density(
                                1 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT2D_Density(
                                2 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                            );
                            time15 += FFT2D_Density(
                                4 as ::core::ffi::c_int,
                                *(*CGlobals::ReRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                *(*CGlobals::ImRhok.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                            );
                        }
                    }
                }
            }
            time6 += Mixing_DM(
                1 as ::core::ffi::c_int,
                LSCF_iter - SCF_iter_shift,
                SCF_iter - SCF_iter_shift,
                SucceedReadingDMfile,
                CGlobals::ReRhok,
                CGlobals::ImRhok,
                CGlobals::Residual_ReRhok,
                CGlobals::Residual_ImRhok,
                CGlobals::ReVk,
                CGlobals::ImVk,
                CGlobals::ReRhoAtomk,
                CGlobals::ImRhoAtomk,
            );
        }
    }
    if CGlobals::Scf_RestartToFile != 0 && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_27098: {
            RestartFileDFT(
                b"write\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                MD_iter,
                &raw mut CGlobals::Uele,
                CGlobals::H,
                CGlobals::CntH,
                &raw mut etime,
            );
            time13 += etime;
            MPI_Barrier(CGlobals::mpi_comm_level1);
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        diagonalize_nc_density(CGlobals::Density_Grid_B);
    }
    if CGlobals::Solver == 9 as ::core::ffi::c_int {
        'port_c_scope_26997: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_27000: {
                    time5 += Cluster_DFT_ON2(
                        b"force\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        LSCF_iter,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                    );
                }
            } else {
                'port_c_scope_27001: {
                    time5 += Cluster_DFT_ON2(
                        b"force\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        LSCF_iter,
                        CGlobals::SpinP_switch,
                        CGlobals::CntH,
                        CGlobals::iCntHNL,
                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        &raw mut Eele0 as *mut ::core::ffi::c_double,
                        &raw mut Eele1 as *mut ::core::ffi::c_double,
                    );
                }
            }
        }
    }
    if CGlobals::orbitalOpt_Force_Skip == 0 {
        time7 += Force(
            CGlobals::H0,
            CGlobals::DS_NL,
            CGlobals::OLP,
            *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
            CGlobals::EDM,
        );
    }
    if CGlobals::scf_stress_flag != 0 {
        'port_c_scope_26954: {
            Stress(
                CGlobals::H0,
                CGlobals::DS_NL,
                CGlobals::OLP,
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
            );
        }
    }
    CGlobals::Pulay_SCF = CGlobals::Pulay_SCF_original;
    if po == 0 as ::core::ffi::c_int
        && CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int
        && 0.3f64 < CGlobals::NormRD[0 as ::core::ffi::c_int as usize]
    {
        'port_c_scope_26927: {
            CGlobals::Scf_RestartFromFile = 0 as ::core::ffi::c_int;
        }
    }
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_26901: {
            printf(
                b"<MD=%2d>  Total Energy\n\0" as *const u8 as *const ::core::ffi::c_char,
                MD_iter,
            );
            fflush(CGlobals::stdout);
        }
    }
    if CGlobals::orbitalOpt_Force_Skip == 0 {
        time8 += Total_Energy(MD_iter, &raw mut ECE as *mut ::core::ffi::c_double);
    }
    CGlobals::Uatom = 0.0f64;
    CGlobals::Ucore = ECE[0 as ::core::ffi::c_int as usize];
    CGlobals::UH0 = ECE[1 as ::core::ffi::c_int as usize];
    CGlobals::Ukin = ECE[2 as ::core::ffi::c_int as usize];
    CGlobals::Una = ECE[3 as ::core::ffi::c_int as usize];
    CGlobals::Unl = ECE[4 as ::core::ffi::c_int as usize];
    CGlobals::UH1 = ECE[5 as ::core::ffi::c_int as usize];
    CGlobals::Uxc0 = ECE[6 as ::core::ffi::c_int as usize];
    CGlobals::Uxc1 = ECE[7 as ::core::ffi::c_int as usize];
    CGlobals::Uhub = ECE[8 as ::core::ffi::c_int as usize];
    CGlobals::Ucs = ECE[9 as ::core::ffi::c_int as usize];
    CGlobals::Uzs = ECE[10 as ::core::ffi::c_int as usize];
    CGlobals::Uzo = ECE[11 as ::core::ffi::c_int as usize];
    CGlobals::Uef = ECE[12 as ::core::ffi::c_int as usize];
    CGlobals::UvdW = ECE[13 as ::core::ffi::c_int as usize];
    CGlobals::Uch = ECE[14 as ::core::ffi::c_int as usize];
    CGlobals::UH_dc = ECE[15 as ::core::ffi::c_int as usize];
    CGlobals::Uxc0_dc = ECE[16 as ::core::ffi::c_int as usize];
    CGlobals::Uxc1_dc = ECE[17 as ::core::ffi::c_int as usize];
    if CGlobals::Solver != 12 as ::core::ffi::c_int {
        'port_c_scope_26623: {
            CGlobals::Utot = CGlobals::Ucore
                + CGlobals::UH0
                + CGlobals::Ukin
                + CGlobals::Una
                + CGlobals::Unl
                + CGlobals::UH1
                + CGlobals::Uxc0
                + CGlobals::Uxc1
                + CGlobals::Uhub
                + CGlobals::Ucs
                + CGlobals::Uzs
                + CGlobals::Uzo
                + CGlobals::Uef
                + CGlobals::UvdW
                + CGlobals::Uch;
            outputfile1(
                2 as ::core::ffi::c_int,
                MD_iter,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                SCF_iter,
                &raw mut file_DFTSCF as *mut ::core::ffi::c_char,
                &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
            );
        }
    } else if CGlobals::Solver == 12 as ::core::ffi::c_int {
        'port_c_scope_26626: {
            CGlobals::Utot = CGlobals::Uele
                + CGlobals::UH1
                + CGlobals::UH_dc
                + CGlobals::Uxc0
                + CGlobals::Uxc1
                + CGlobals::Uxc0_dc
                + CGlobals::Uxc1_dc
                + CGlobals::Ucore
                + CGlobals::UH0;
            outputfile1(
                3 as ::core::ffi::c_int,
                MD_iter,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                SCF_iter,
                &raw mut file_DFTSCF as *mut ::core::ffi::c_char,
                &raw mut ChemP_e0 as *mut ::core::ffi::c_double,
            );
        }
    }
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    if CGlobals::Solver != 12 as ::core::ffi::c_int
        && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_26052: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"             Total Energy (Hartree) at MD =%2d           \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uele  = %20.12f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uele,
            );
            printf(
                b"  Ukin  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Ukin,
            );
            printf(
                b"  UH0   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UH0,
            );
            printf(
                b"  UH1   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UH1,
            );
            printf(
                b"  Una   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Una,
            );
            printf(
                b"  Unl   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Unl,
            );
            printf(
                b"  Uxc0  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc0,
            );
            printf(
                b"  Uxc1  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc1,
            );
            printf(
                b"  Ucore = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Ucore,
            );
            printf(
                b"  Uhub  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uhub,
            );
            printf(
                b"  Ucs   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Ucs,
            );
            printf(
                b"  Uzs   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uzs,
            );
            printf(
                b"  Uzo   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uzo,
            );
            printf(
                b"  Uef   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uef,
            );
            printf(
                b"  UvdW  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UvdW,
            );
            printf(
                b"  Uch   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uch,
            );
            printf(
                b"  Utot  = %20.12f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Utot,
            );
            printf(
                b"  UpV   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UpV,
            );
            printf(
                b"  Enpy  = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Utot + CGlobals::UpV,
            );
            printf(b"  Note:\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"  Uele:   band energy\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"  Ukin:   kinetic energy\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  UH0:    electric part of screened Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UH1:    difference electron-electron Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Una:    neutral atom potential energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Unl:    non-local potential energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc0:   exchange-correlation energy for alpha spin\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc1:   exchange-correlation energy for beta spin\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Ucore:  core-core Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b"  Uhub:   LDA+U energy\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  Ucs:    constraint energy for spin orientation\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uzs:    Zeeman term for spin magnetic moment\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uzo:    Zeeman term for orbital magnetic moment\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uef:    electric energy by electric field\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UvdW:   semi-empirical vdW energy \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uch:    penalty term to create a core hole\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UpV:    pressure times volume\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"  Enpy:   Enthalpy = Utot + UpV\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"  (see also PRB 72, 045121(2005) for the energy contributions)\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    } else if CGlobals::Solver == 12 as ::core::ffi::c_int
        && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_26055: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"             Total Energy (Hartree) at MD =%2d           \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uele    = %20.12f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uele,
            );
            printf(
                b"  UH0     = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UH0,
            );
            printf(
                b"  UH1     = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UH1,
            );
            printf(
                b"  Uxc0    = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc0,
            );
            printf(
                b"  Uxc1    = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc1,
            );
            printf(
                b"  UH_dc   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UH_dc,
            );
            printf(
                b"  Uxc0_dc = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc0_dc,
            );
            printf(
                b"  Uxc1_dc = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Uxc1_dc,
            );
            printf(
                b"  Ucore   = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Ucore,
            );
            printf(
                b"  UvdW    = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UvdW,
            );
            printf(
                b"  Utot    = %20.12f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Utot,
            );
            printf(
                b"  UpV     = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UpV,
            );
            printf(
                b"  Enpy    = %20.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Utot + CGlobals::UpV,
            );
            printf(b"  Note:\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"  Uele:    band energy\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  UH0:     electric part of screened Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UH1:     difference electron-electron Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc0:    exchange-correlation energy for alpha spin\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc1:    exchange-correlation energy for beta spin\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UH_dc:   double counting term related to UH0+UH1\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc0_dc: double counting term related to Uxc0\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Uxc1_dc: double counting term related to Uxc0\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  Ucore:   core-core Coulomb energy\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UvdW:    semi-empirical vdW energy \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  UpV:     pressure times volume\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"  Enpy:    Enthalpy = Utot + UpV\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_25892: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"           Computational times (s) at MD =%2d            \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                MD_iter,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  DFT in total      = %10.5f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                time0,
            );
            printf(
                b"  Set_OLP_Kin       = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time1,
            );
            printf(
                b"  Set_Nonlocal      = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time2,
            );
            printf(
                b"  Set_ProExpn_VNA   = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time12,
            );
            printf(
                b"  Set_Hamiltonian   = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time3,
            );
            printf(
                b"  Poisson           = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time4,
            );
            printf(
                b"  diagonalization   = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time5,
            );
            printf(
                b"  Mixing_DM         = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time6,
            );
            printf(
                b"  Force             = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time7,
            );
            printf(
                b"  Total_Energy      = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time8,
            );
            printf(
                b"  Set_Aden_Grid     = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time9,
            );
            printf(
                b"  Set_Orbitals_Grid = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time10,
            );
            printf(
                b"  Set_Density_Grid  = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time11,
            );
            printf(
                b"  RestartFileDFT    = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time13,
            );
            printf(
                b"  Mulliken_Charge   = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time14,
            );
            printf(
                b"  FFT(2D)_Density   = %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                time15,
            );
        }
    }
    if CGlobals::flag_export_DM > 0 as ::core::ffi::c_int {
        'port_c_scope_24966: {
            if CGlobals::flag_energy_range_DM > 0 as ::core::ffi::c_int {
                'port_c_scope_25040: {
                    Allocate_DM_for_LPQ();
                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_25044: {
                            match CGlobals::Solver {
                                2 => {
                                    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                        'port_c_scope_25711: {
                                            Cluster_DFT_Col_DMmu(
                                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                LSCF_iter,
                                                CGlobals::SpinP_switch,
                                                CGlobals::ko_col,
                                                CGlobals::H,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::MP,
                                                CGlobals::is2,
                                                CGlobals::ie2,
                                                CGlobals::Ss_Re,
                                                CGlobals::Cs_Re,
                                                CGlobals::Hs_Re,
                                                CGlobals::CDM1,
                                                CGlobals::size_H1,
                                                CGlobals::SP_NZeros,
                                                CGlobals::SP_Atoms,
                                                CGlobals::EVec1_Re,
                                                CGlobals::Work1,
                                            );
                                        }
                                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_25714: {
                                            Cluster_DFT_NonCol_DMmu(
                                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                LSCF_iter,
                                                CGlobals::SpinP_switch,
                                                CGlobals::ko_noncol,
                                                CGlobals::H,
                                                CGlobals::iHNL,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::iDMmu,
                                                CGlobals::MP,
                                                CGlobals::is2,
                                                CGlobals::ie2,
                                                CGlobals::Ss_Re,
                                                CGlobals::Cs_Re,
                                                CGlobals::rHs11_Re,
                                                CGlobals::rHs12_Re,
                                                CGlobals::rHs22_Re,
                                                CGlobals::iHs11_Re,
                                                CGlobals::iHs12_Re,
                                                CGlobals::iHs22_Re,
                                                CGlobals::Ss2_Cx,
                                                CGlobals::Hs2_Cx,
                                                CGlobals::Cs2_Cx,
                                                CGlobals::CDM1,
                                                CGlobals::size_H1,
                                                CGlobals::EVec1_NonCol,
                                                CGlobals::Work1,
                                            );
                                        }
                                    }
                                }
                                3 => {
                                    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                        'port_c_scope_25522: {
                                            Band_DFT_Col_DMmu(
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::H,
                                                CGlobals::iHNL,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::S1,
                                                CGlobals::CDM1,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_25523: {
                                            Band_DFT_NonCol_DMmu(
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::H,
                                                CGlobals::iHNL,
                                                *CGlobals::OLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::iDMmu,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko_noncol,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::Hs11_Cx,
                                                CGlobals::Hs22_Cx,
                                                CGlobals::Hs12_Cx,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::Ss2_Cx,
                                                CGlobals::Cs2_Cx,
                                                CGlobals::Hs2_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    }
                                }
                                1 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | _ => {}
                            }
                        }
                    } else {
                        'port_c_scope_25045: {
                            match CGlobals::Solver {
                                2 => {
                                    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                        'port_c_scope_25373: {
                                            Cluster_DFT_Col_DMmu(
                                                b"scf\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                LSCF_iter,
                                                CGlobals::SpinP_switch,
                                                CGlobals::ko_col,
                                                CGlobals::CntH,
                                                *CGlobals::CntOLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::MP,
                                                CGlobals::is2,
                                                CGlobals::ie2,
                                                CGlobals::Ss_Re,
                                                CGlobals::Cs_Re,
                                                CGlobals::Hs_Re,
                                                CGlobals::CDM1,
                                                CGlobals::size_H1,
                                                CGlobals::SP_NZeros,
                                                CGlobals::SP_Atoms,
                                                CGlobals::EVec1_Re,
                                                CGlobals::Work1,
                                            );
                                        }
                                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_25376: {}
                                    }
                                }
                                3 => {
                                    if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                                        'port_c_scope_25093: {
                                            Band_DFT_Col_DMmu(
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::CntH,
                                                CGlobals::iCntHNL,
                                                *CGlobals::CntOLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::S1,
                                                CGlobals::CDM1,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_25094: {
                                            Band_DFT_NonCol_DMmu(
                                                LSCF_iter,
                                                CGlobals::Kspace_grid1,
                                                CGlobals::Kspace_grid2,
                                                CGlobals::Kspace_grid3,
                                                CGlobals::SpinP_switch,
                                                CGlobals::CntH,
                                                CGlobals::iCntHNL,
                                                *CGlobals::CntOLP
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                CGlobals::DMmu,
                                                CGlobals::iDMmu,
                                                CGlobals::MP,
                                                CGlobals::order_GA,
                                                CGlobals::ko_noncol,
                                                CGlobals::koS,
                                                CGlobals::EIGEN_Band,
                                                CGlobals::H1,
                                                CGlobals::Hs11_Cx,
                                                CGlobals::Hs22_Cx,
                                                CGlobals::Hs12_Cx,
                                                CGlobals::EVec1_Cx,
                                                CGlobals::Ss_Cx,
                                                CGlobals::Cs_Cx,
                                                CGlobals::Hs_Cx,
                                                CGlobals::Ss2_Cx,
                                                CGlobals::Cs2_Cx,
                                                CGlobals::Hs2_Cx,
                                                CGlobals::k_op,
                                                CGlobals::T_k_op,
                                                CGlobals::T_k_ID,
                                                CGlobals::T_KGrids1,
                                                CGlobals::T_KGrids2,
                                                CGlobals::T_KGrids3,
                                                CGlobals::myworld1,
                                                CGlobals::NPROCS_ID1,
                                                CGlobals::Comm_World1,
                                                CGlobals::NPROCS_WD1,
                                                CGlobals::Comm_World_StartID1,
                                                CGlobals::MPI_CommWD1,
                                                CGlobals::myworld2,
                                                CGlobals::NPROCS_ID2,
                                                CGlobals::NPROCS_WD2,
                                                CGlobals::Comm_World2,
                                                CGlobals::Comm_World_StartID2,
                                                CGlobals::MPI_CommWD2,
                                            );
                                        }
                                    }
                                }
                                1 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | _ => {}
                            }
                        }
                    }
                }
            }
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                'port_c_scope_25025: {
                    mkdir(
                        b"OpenMX_LPQ_DM\0" as *const u8 as *const ::core::ffi::c_char,
                        0o755 as __mode_t,
                    );
                }
            }
            if CGlobals::flag_energy_range_DM > 0 as ::core::ffi::c_int {
                'port_c_scope_24971: {
                    out_openmx_lpq(
                        Cnt_kind,
                        Calc_CntOrbital_ON,
                        CGlobals::DMmu,
                        CGlobals::iDMmu,
                    );
                    Free_Arrays_DM_for_LPQ();
                }
            } else {
                'port_c_scope_24972: {
                    out_openmx_lpq(
                        Cnt_kind,
                        Calc_CntOrbital_ON,
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    }
    if CGlobals::MO_fileout == 1 as ::core::ffi::c_int
        && CGlobals::MO_Nkpoint > 0 as ::core::ffi::c_int
        && (CGlobals::Solver == 3 as ::core::ffi::c_int
            || CGlobals::PeriodicGamma_flag == 1 as ::core::ffi::c_int)
    {
        'port_c_scope_24890: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_24893: {
                    Band_DFT_MO(
                        CGlobals::MO_Nkpoint,
                        CGlobals::MO_kpoint,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            } else {
                'port_c_scope_24894: {
                    Band_DFT_MO(
                        CGlobals::MO_Nkpoint,
                        CGlobals::MO_kpoint,
                        CGlobals::SpinP_switch,
                        CGlobals::CntH,
                        CGlobals::iCntHNL,
                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    }
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(5 as ::core::ffi::c_int as isize) += time1;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(6 as ::core::ffi::c_int as isize) += time2;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(7 as ::core::ffi::c_int as isize) += time3;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(8 as ::core::ffi::c_int as isize) += time4;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(9 as ::core::ffi::c_int as isize) += time5;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(10 as ::core::ffi::c_int as isize) +=
        time6;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(11 as ::core::ffi::c_int as isize) +=
        time7;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(12 as ::core::ffi::c_int as isize) +=
        time8;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(13 as ::core::ffi::c_int as isize) +=
        time9;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(14 as ::core::ffi::c_int as isize) +=
        time10;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(15 as ::core::ffi::c_int as isize) +=
        time11;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(16 as ::core::ffi::c_int as isize) +=
        time12;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(17 as ::core::ffi::c_int as isize) +=
        time13;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(18 as ::core::ffi::c_int as isize) +=
        time14;
    *(*CGlobals::CompTime.offset(myid0 as isize)).offset(19 as ::core::ffi::c_int as isize) +=
        time15;
    if CGlobals::unfold_electronic_band == 1 as ::core::ffi::c_int
        && (CGlobals::UnfoldBand_Nkpath > 0 as ::core::ffi::c_int
            || CGlobals::unfold_Nkpoint > 0 as ::core::ffi::c_int)
        && (CGlobals::Solver == 2 as ::core::ffi::c_int
            || CGlobals::Solver == 3 as ::core::ffi::c_int)
    {
        'port_c_scope_24634: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_24637: {
                    Unfolding_Bands(
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            } else {
                'port_c_scope_24638: {
                    Unfolding_Bands(
                        CGlobals::SpinP_switch,
                        CGlobals::CntH,
                        CGlobals::iCntHNL,
                        *CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    }
    if CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_Col(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_NonCol(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Band_Col(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_Band_NonCol(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 4 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_NEGF_NonCol(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 11 as ::core::ffi::c_int {
        'port_c_scope_17640: {
            Divide_Conquer_LNO(
                b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                MD_iter,
                LSCF_iter,
                SucceedReadingDMfile,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
            );
        }
    } else if CGlobals::Solver == 12 as ::core::ffi::c_int
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_Col(2 as ::core::ffi::c_int);
    } else if CGlobals::Solver == 12 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        Allocate_Free_Cluster_NonCol(2 as ::core::ffi::c_int);
    }
    if (CGlobals::xanes_gs_fileout == 1 as ::core::ffi::c_int
        || CGlobals::xanes_calc == 1 as ::core::ffi::c_int)
        && CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int
    {
        'port_c_scope_13738: {
            let mut command: [::core::ffi::c_char; 500] = [0; 500];
            if CGlobals::xanes_gs_fileout == 1 as ::core::ffi::c_int {
                sprintf(
                    &raw mut command as *mut ::core::ffi::c_char,
                    b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                sprintf(
                    &raw mut command as *mut ::core::ffi::c_char,
                    b"xanes\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            Allocate_Free_Cluster_Col(1 as ::core::ffi::c_int);
            time5 += Cluster_DFT_Col(
                &raw mut command as *mut ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                CGlobals::SpinP_switch,
                CGlobals::ko_col,
                CGlobals::H,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
                CGlobals::myworld1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
                CGlobals::MPI_CommWD1,
                CGlobals::MP,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::Ss_Re,
                CGlobals::Cs_Re,
                CGlobals::Hs_Re,
                CGlobals::CDM1,
                CGlobals::EDM1,
                CGlobals::PDM1,
                CGlobals::size_H1,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
                CGlobals::EVec1_Re,
                CGlobals::Work1,
            );
            Allocate_Free_Cluster_Col(2 as ::core::ffi::c_int);
        }
    } else if (CGlobals::xanes_gs_fileout == 1 as ::core::ffi::c_int
        || CGlobals::xanes_calc == 1 as ::core::ffi::c_int)
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_13741: {
            let mut command: [::core::ffi::c_char; 500] = [0; 500];
            if CGlobals::xanes_gs_fileout == 1 as ::core::ffi::c_int {
                sprintf(
                    &raw mut command as *mut ::core::ffi::c_char,
                    b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                sprintf(
                    &raw mut command as *mut ::core::ffi::c_char,
                    b"xanes\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            Allocate_Free_Cluster_NonCol(1 as ::core::ffi::c_int);
            time5 += Cluster_DFT_NonCol(
                &raw mut command as *mut ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                CGlobals::SpinP_switch,
                CGlobals::ko_noncol,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                &raw mut Eele0 as *mut ::core::ffi::c_double,
                &raw mut Eele1 as *mut ::core::ffi::c_double,
                CGlobals::MP,
                CGlobals::is2,
                CGlobals::ie2,
                CGlobals::Ss_Re,
                CGlobals::Cs_Re,
                CGlobals::rHs11_Re,
                CGlobals::rHs12_Re,
                CGlobals::rHs22_Re,
                CGlobals::iHs11_Re,
                CGlobals::iHs12_Re,
                CGlobals::iHs22_Re,
                CGlobals::Ss2_Cx,
                CGlobals::Hs2_Cx,
                CGlobals::Cs2_Cx,
                CGlobals::CDM1,
                CGlobals::size_H1,
                CGlobals::EVec1_NonCol,
                CGlobals::Work1,
            );
            Allocate_Free_Cluster_NonCol(2 as ::core::ffi::c_int);
        }
    }
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    sprintf(
        &raw mut nanchar as *mut ::core::ffi::c_char,
        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::NormRD[0 as ::core::ffi::c_int as usize],
    );
    if !strstr(
        &raw mut nanchar as *mut ::core::ffi::c_char,
        b"nan\0" as *const u8 as *const ::core::ffi::c_char,
    )
    .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"inf\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        'port_c_scope_13649: {
            if myid0 == Host_ID {
                'port_c_scope_13661: {
                    printf(
                        b"The calculation was terminated due to the illegal SCF calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    sprintf(
        &raw mut nanchar as *mut ::core::ffi::c_char,
        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Utot,
    );
    if !strstr(
        &raw mut nanchar as *mut ::core::ffi::c_char,
        b"nan\0" as *const u8 as *const ::core::ffi::c_char,
    )
    .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"inf\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
        || !strstr(
            &raw mut nanchar as *mut ::core::ffi::c_char,
            b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
        )
        .is_null()
    {
        'port_c_scope_13553: {
            if myid0 == Host_ID {
                'port_c_scope_13567: {
                    printf(
                        b"The calculation was terminated due to the illegal SCF calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::scf_convergence_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13504: {
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_13530: {
                    printf(
                        b"\nThe SCF was achieved at MD=%4d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MD_iter,
                    );
                }
            }
        }
    } else {
        'port_c_scope_13505: {
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_13508: {
                    printf(
                        b"\nThe SCF was not fully achieved at MD=%4d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        MD_iter,
                    );
                }
            }
        }
    }
    Allocate_Free_GridData(2 as ::core::ffi::c_int);
    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        Allocate_Free_OrbOpt(2 as ::core::ffi::c_int);
    }
    if CGlobals::Solver == 4 as ::core::ffi::c_int {
        'port_c_scope_11016: {
            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                'port_c_scope_11028: {
                    TRAN_Deallocate_Lead_Region();
                    TRAN_Deallocate_Cregion(CGlobals::SpinP_switch);
                }
            } else {
                'port_c_scope_11029: {
                    TRAN_Deallocate_Lead_Region_NC();
                    TRAN_Deallocate_Cregion_NC(CGlobals::SpinP_switch);
                }
            }
            TRAN_Deallocate_Electrode_Grid(CGlobals::Ngrid2);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    return time0;
}
unsafe extern "C" fn Read_SCF_keywords() {
    let mut po: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"%s%s_SCF_keywords\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    if myid == Host_ID {
        'port_c_scope_33165: {
            fp = fopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                po = 1 as ::core::ffi::c_int;
            } else {
                po = 0 as ::core::ffi::c_int;
            }
            if po == 1 as ::core::ffi::c_int {
                'port_c_scope_33169: {
                    printf(
                        b"\n The keywords for SCF iteration are renewed by %s.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut fname as *mut ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    input_open(&raw mut fname as *mut ::core::ffi::c_char);
                    input_int(
                        b"scf.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::DFTSCF_loop,
                        CGlobals::DFTSCF_loop,
                    );
                    input_double(
                        b"scf.Min.Mixing.Weight\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::Min_Mixing_weight,
                        CGlobals::Min_Mixing_weight,
                    );
                    input_double(
                        b"scf.Max.Mixing.Weight\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::Max_Mixing_weight,
                        CGlobals::Max_Mixing_weight,
                    );
                    input_double(
                        b"scf.Kerker.factor\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::Kerker_factor,
                        CGlobals::Kerker_factor,
                    );
                    input_int(
                        b"scf.Mixing.StartPulay\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::Pulay_SCF,
                        CGlobals::Pulay_SCF,
                    );
                    input_double(
                        b"scf.criterion\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::SCF_Criterion,
                        CGlobals::SCF_Criterion,
                    );
                    input_close();
                }
            }
        }
    }
    MPI_Bcast(
        &raw mut po as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    if po == 1 as ::core::ffi::c_int {
        'port_c_scope_33032: {
            MPI_Bcast(
                &raw mut CGlobals::DFTSCF_loop as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                &raw mut CGlobals::Min_Mixing_weight as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                &raw mut CGlobals::Max_Mixing_weight as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                &raw mut CGlobals::Kerker_factor as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                &raw mut CGlobals::Pulay_SCF as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                &raw mut CGlobals::SCF_Criterion as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
        }
    }
}
unsafe extern "C" fn Output_Energies_Forces(mut fp: *mut FILE) {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut AEx: ::core::ffi::c_double = 0.;
    let mut AEy: ::core::ffi::c_double = 0.;
    let mut AEz: ::core::ffi::c_double = 0.;
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"                     Energies (Hartree)                    \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"    Uatom                         = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uatom,
    );
    fprintf(
        fp,
        b"    Uele for   up-spin (OS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_OS0,
    );
    fprintf(
        fp,
        b"    Uele for   up-spin (IS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_IS0,
    );
    fprintf(
        fp,
        b"    Uele for down-spin (OS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_OS1,
    );
    fprintf(
        fp,
        b"    Uele for down-spin (IS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_IS1,
    );
    fprintf(
        fp,
        b"    Uxc for up-spin               = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uxc0,
    );
    fprintf(
        fp,
        b"    Uxc for down-spin             = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uxc1,
    );
    fprintf(
        fp,
        b"    UH0                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH0,
    );
    fprintf(
        fp,
        b"    UH1                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH1,
    );
    fprintf(
        fp,
        b"    UH2                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH2,
    );
    fprintf(
        fp,
        b"    Ucore                         = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Ucore,
    );
    fprintf(
        fp,
        b"    Udc  (Uxc+UH0+UH1+UH2+Ucore)  = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Udc,
    );
    fprintf(
        fp,
        b"    Utot (Uele+Udc)               = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Utot,
    );
    fprintf(
        fp,
        b"    Ucoh (Utot-Uatom)             = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Ucoh,
    );
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"                  Energies/atom (Hartree)                  \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"    Uatom                         = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uatom / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uele for   up-spin (OS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_OS0 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uele for   up-spin (IS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_IS0 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uele for down-spin (OS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_OS1 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uele for down-spin (IS)       = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uele_IS1 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uxc for up-spin               = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uxc0 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Uxc for down-spin             = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Uxc1 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    UH0                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH0 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    UH1                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH1 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    UH2                           = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::UH2 / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Ucore                         = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Ucore / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Udc  (Uxc+UH0+UH1+UH2+Ucore)  = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Udc / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Utot (Uele+Udc)               = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Utot / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(
        fp,
        b"    Ucoh (Utot-Uatom)             = %20.14f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::Ucoh / CGlobals::atomnum as ::core::ffi::c_double,
    );
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"               Force on Atom (Hartree/bohr)                \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"                   Fx            Fy            Fz\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_41425: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_41755: {
                fprintf(
                    fp,
                    b"   %i %i        %12.9f  %12.9f  %12.9f\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ct_AN,
                    *CGlobals::WhatSpecies.offset(ct_AN as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(18 as ::core::ffi::c_int as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(19 as ::core::ffi::c_int as isize),
                );
                sumx = sumx
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize);
                sumy = sumy
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(18 as ::core::ffi::c_int as isize);
                sumz = sumz
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(19 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"   Sum of F   %12.9f  %12.9f  %12.9f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sumx,
        sumy,
        sumz,
    );
    AEx = sumx / CGlobals::atomnum as ::core::ffi::c_double;
    AEy = sumy / CGlobals::atomnum as ::core::ffi::c_double;
    AEz = sumz / CGlobals::atomnum as ::core::ffi::c_double;
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"            Corrected Force on Atom (Hartree/bohr)         \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"***********************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"                   Fx            Fy            Fz\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_41442: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_41472: {
                *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(17 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                    .offset(ct_AN as isize))
                .offset(17 as ::core::ffi::c_int as isize)
                    + AEx;
                *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(18 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                    .offset(ct_AN as isize))
                .offset(18 as ::core::ffi::c_int as isize)
                    + AEy;
                *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(19 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                    .offset(ct_AN as isize))
                .offset(19 as ::core::ffi::c_int as isize)
                    + AEz;
                fprintf(
                    fp,
                    b"   %i %i        %12.9f  %12.9f  %12.9f\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ct_AN,
                    *CGlobals::WhatSpecies.offset(ct_AN as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(18 as ::core::ffi::c_int as isize),
                    -*(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(19 as ::core::ffi::c_int as isize),
                );
                sumx = sumx
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(17 as ::core::ffi::c_int as isize);
                sumy = sumy
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(18 as ::core::ffi::c_int as isize);
                sumz = sumz
                    - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(19 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fprintf(
        fp,
        b"   Sum of F   %12.9f  %12.9f  %12.9f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sumx,
        sumy,
        sumz,
    );
}
unsafe extern "C" fn Calc_optical_conductivities_dielectric_functions(
    mut myid0: ::core::ffi::c_int,
    mut ko_col: *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut order_GA: *mut ::core::ffi::c_int,
    mut ko: *mut ::core::ffi::c_double,
    mut koS: *mut ::core::ffi::c_double,
    mut EIGEN_Band: *mut *mut *mut ::core::ffi::c_double,
    mut S1: *mut ::core::ffi::c_double,
    mut H1: *mut ::core::ffi::c_double,
    mut CDM1: *mut ::core::ffi::c_double,
    mut H_Band_Col: *mut *mut dcomplex,
    mut S_Band: *mut *mut dcomplex,
    mut EDM1: *mut ::core::ffi::c_double,
    mut myworld1: ::core::ffi::c_int,
    mut myworld2: ::core::ffi::c_int,
    mut NPROCS_ID1: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut NPROCS_ID2: *mut ::core::ffi::c_int,
    mut NPROCS_WD2: *mut ::core::ffi::c_int,
    mut Comm_World2: *mut ::core::ffi::c_int,
    mut Comm_World_StartID2: *mut ::core::ffi::c_int,
    mut MPI_CommWD2: *mut MPI_Comm,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
    mut EVec1_Re: *mut *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut Ss_Re: *mut ::core::ffi::c_double,
    mut Cs_Re: *mut ::core::ffi::c_double,
    mut Hs_Re: *mut ::core::ffi::c_double,
    mut Ss_Cx: *mut dcomplex,
    mut Cs_Cx: *mut dcomplex,
    mut Hs_Cx: *mut dcomplex,
) -> ::core::ffi::c_double {
    let mut Stime_CDDF: ::core::ffi::c_double = 0.;
    let mut Etime_CDDF: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    dtime(&raw mut Stime_CDDF);
    if myid0 == Host_ID {
        printf(b"\n<Optical calculations start>\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        CGlobals::CDDF_approach = 1 as ::core::ffi::c_int;
    }
    if CGlobals::CDDF_approach == 1 as ::core::ffi::c_int {
        Calc_OLP_r(1 as ::core::ffi::c_int, myid0);
    }
    match CGlobals::Solver {
        2 => {
            time5 = Cluster_DFT_Optical_ScaLAPACK(
                b"scf\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                CGlobals::SpinP_switch,
                ko_col,
                CGlobals::H,
                CGlobals::iHNL,
                *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                CGlobals::EDM,
                ::core::ptr::null_mut::<EXX_t>(),
                ::core::ptr::null_mut::<*mut *mut *mut dcomplex>(),
                ::core::ptr::null_mut::<::core::ffi::c_double>(),
                Eele0,
                Eele1,
                myworld1,
                NPROCS_ID1,
                Comm_World1,
                NPROCS_WD1,
                Comm_World_StartID1,
                MPI_CommWD1,
                is2,
                ie2,
                Ss_Re,
                Cs_Re,
                Hs_Re,
                CDM1,
                size_H1,
                SP_NZeros,
                SP_Atoms,
                EVec1_Re,
                Work1,
            );
        }
        3 => {
            if CGlobals::SpinP_switch <= 1 as ::core::ffi::c_int {
                'port_c_scope_30179: {
                    time5 = Band_DFT_Col_Optical_ScaLAPACK(
                        1 as ::core::ffi::c_int,
                        CGlobals::CDDF_Kspace_grid1,
                        CGlobals::CDDF_Kspace_grid2,
                        CGlobals::CDDF_Kspace_grid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        Eele0,
                        Eele1,
                        MP,
                        order_GA,
                        ko,
                        koS,
                        H1,
                        S1,
                        CDM1,
                        EDM1,
                        H_Band_Col,
                    );
                }
            } else {
                'port_c_scope_30180: {
                    time5 = Band_DFT_NonCol_Optical(
                        1 as ::core::ffi::c_int,
                        koS,
                        S_Band,
                        CGlobals::CDDF_Kspace_grid1,
                        CGlobals::CDDF_Kspace_grid2,
                        CGlobals::CDDF_Kspace_grid3,
                        CGlobals::SpinP_switch,
                        CGlobals::H,
                        CGlobals::iHNL,
                        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::DM.offset(0 as ::core::ffi::c_int as isize),
                        CGlobals::EDM,
                        Eele0,
                        Eele1,
                    );
                }
            }
        }
        _ => {}
    }
    dtime(&raw mut Etime_CDDF);
    if myid0 == Host_ID {
        printf(
            b"<Optical calculations end, time=%7.5f (s)>\n\0" as *const u8
                as *const ::core::ffi::c_char,
            Etime_CDDF - Stime_CDDF,
        );
    }
    if CGlobals::CDDF_approach == 1 as ::core::ffi::c_int {
        free_OLP_r();
    }
    return Etime_CDDF - Stime_CDDF;
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Band_Col(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1_Cx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut size_EVec1_guiding: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut ke: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_22284: {
            spinmax = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_22288: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_24527: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::koS = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::H1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::S1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::CDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::EDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::k_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_22305: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_24267: {
                        let fresh31 = &raw mut *CGlobals::k_op.offset(i as isize);
                        *fresh31 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_24269: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_24273: {
                                    let fresh32 = &raw mut *(*CGlobals::k_op.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh32 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_22306: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_24212: {
                        'port_c_scope_24213: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_24217: {
                                    'port_c_scope_24218: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_24222: {
                                                *(*(*CGlobals::k_op.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = -(999 as ::core::ffi::c_int);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if CGlobals::way_of_kpoint == 1 as ::core::ffi::c_int {
                'port_c_scope_23814: {
                    'port_c_scope_24058: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Kspace_grid1 {
                            'port_c_scope_24062: {
                                'port_c_scope_24063: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::Kspace_grid2 {
                                        'port_c_scope_24067: {
                                            'port_c_scope_24068: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < CGlobals::Kspace_grid3 {
                                                    'port_c_scope_24072: {
                                                        if *(*(*CGlobals::k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize)
                                                            == -(999 as ::core::ffi::c_int)
                                                        {
                                                            'port_c_scope_24075: {
                                                                k_inversion(
                                                                    i,
                                                                    j,
                                                                    k,
                                                                    CGlobals::Kspace_grid1,
                                                                    CGlobals::Kspace_grid2,
                                                                    CGlobals::Kspace_grid3,
                                                                    &raw mut ii,
                                                                    &raw mut ij,
                                                                    &raw mut ik,
                                                                );
                                                                if i == ii && j == ij && k == ik {
                                                                    'port_c_scope_24079: {
                                                                        *(*(*CGlobals::k_op
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_24080: {
                                                                        *(*(*CGlobals::k_op
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            2 as ::core::ffi::c_int;
                                                                        *(*(*CGlobals::k_op
                                                                            .offset(
                                                                                ii as isize,
                                                                            ))
                                                                        .offset(ij as isize))
                                                                        .offset(ik as isize) =
                                                                            0 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            } else if CGlobals::way_of_kpoint == 3 as ::core::ffi::c_int {
                'port_c_scope_23817: {
                    'port_c_scope_23818: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Kspace_grid1 {
                            'port_c_scope_23822: {
                                'port_c_scope_23823: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::Kspace_grid2 {
                                        'port_c_scope_23827: {
                                            'port_c_scope_23828: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < CGlobals::Kspace_grid3 {
                                                    'port_c_scope_23832: {
                                                        if *(*(*CGlobals::k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize)
                                                            == -(999 as ::core::ffi::c_int)
                                                        {
                                                            'port_c_scope_23835: {
                                                                if i == 0 as ::core::ffi::c_int
                                                                    || 2 as ::core::ffi::c_int * i
                                                                        == CGlobals::Kspace_grid1
                                                                {
                                                                    'port_c_scope_23989: {
                                                                        ii = i;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23990: {
                                                                        ii = CGlobals::Kspace_grid1
                                                                            - i;
                                                                    }
                                                                }
                                                                if j == 0 as ::core::ffi::c_int
                                                                    || 2 as ::core::ffi::c_int * j
                                                                        == CGlobals::Kspace_grid2
                                                                {
                                                                    'port_c_scope_23962: {
                                                                        ij = j;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23963: {
                                                                        ij = CGlobals::Kspace_grid2
                                                                            - j;
                                                                    }
                                                                }
                                                                if k == 0 as ::core::ffi::c_int
                                                                    || 2 as ::core::ffi::c_int * k
                                                                        == CGlobals::Kspace_grid3
                                                                {
                                                                    'port_c_scope_23935: {
                                                                        ik = k;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23936: {
                                                                        ik = CGlobals::Kspace_grid3
                                                                            - k;
                                                                    }
                                                                }
                                                                if (i == 0 as ::core::ffi::c_int
                                                                    || 2 as ::core::ffi::c_int * i
                                                                        == CGlobals::Kspace_grid1)
                                                                    && (j
                                                                        == 0 as ::core::ffi::c_int
                                                                        || 2 as ::core::ffi::c_int
                                                                            * j
                                                                            == CGlobals::Kspace_grid2)
                                                                    && (k
                                                                        == 0 as ::core::ffi::c_int
                                                                        || 2 as ::core::ffi::c_int
                                                                            * k
                                                                            == CGlobals::Kspace_grid3)
                                                                {
                                                                    'port_c_scope_23841: {
                                                                        *(*(*CGlobals::k_op
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23842: {
                                                                        *(*(*CGlobals::k_op
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            2 as ::core::ffi::c_int;
                                                                        *(*(*CGlobals::k_op.offset(
                                                                            ii as isize,
                                                                        ))
                                                                        .offset(ij as isize))
                                                                        .offset(ik as isize) =
                                                                            0 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_22309: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_23754: {
                        'port_c_scope_23755: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_23759: {
                                    'port_c_scope_23760: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_23764: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*CGlobals::k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_23767: {
                                                        CGlobals::T_knum += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::global_T_knum = CGlobals::T_knum;
            CGlobals::T_KGrids1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::T_k_ID = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_22316: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_23669: {
                        let fresh33 = &raw mut *CGlobals::T_k_ID.offset(i as isize);
                        *fresh33 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::EIGEN_Band = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinmax as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_22318: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_23563: {
                        let fresh34 = &raw mut *CGlobals::EIGEN_Band.offset(i as isize);
                        *fresh34 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_23565: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_23569: {
                                    let fresh35 = &raw mut *(*CGlobals::EIGEN_Band
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh35 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_23571: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::n + 1 as ::core::ffi::c_int {
                                            *(*(*CGlobals::EIGEN_Band.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize) = 1.0e+5f64;
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_23507: {
                    CGlobals::H_Band_Col = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_23509: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_23513: {
                                let fresh36 = &raw mut *CGlobals::H_Band_Col.offset(j as isize);
                                *fresh36 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            j += 1;
                        }
                    }
                }
            }
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            if CGlobals::T_knum <= numprocs1 {
                CGlobals::Num_Comm_World2 = CGlobals::T_knum;
            } else {
                CGlobals::Num_Comm_World2 = numprocs1;
            }
            CGlobals::NPROCS_ID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD2 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                myid1,
                numprocs1,
                CGlobals::Num_Comm_World2,
                &raw mut CGlobals::myworld2,
                CGlobals::MPI_CommWD2,
                CGlobals::NPROCS_ID2,
                CGlobals::Comm_World2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World_StartID2,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut myid2,
            );
            n3 = CGlobals::n;
            av_num = n3 as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            ke = (av_num * (myid2 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid2 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid2 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid2 == numprocs2 - 1 as ::core::ffi::c_int {
                ke = n3;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Cx = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(spinmax as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_22345: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_23174: {
                        let fresh37 = &raw mut *CGlobals::EVec1_Cx.offset(spin as isize);
                        *fresh37 = malloc(
                            (::core::mem::size_of::<dcomplex>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(n3 as size_t),
                        ) as *mut dcomplex;
                    }
                    spin += 1;
                }
            }
            size_EVec1_Cx = spinmax * k * n3;
            Set_BLACS_variables(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                numprocs2,
                myid2,
                CGlobals::n,
                CGlobals::n,
                &raw mut CGlobals::np_rows,
                &raw mut CGlobals::np_cols,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut CGlobals::my_pcol,
                &raw mut CGlobals::na_rows,
                &raw mut CGlobals::na_cols,
                &raw mut CGlobals::bhandle2,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows_max,
                &raw mut CGlobals::na_cols_max,
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            );
            'port_c_scope_22348: {
                i = 0 as ::core::ffi::c_int;
                while i < 9 as ::core::ffi::c_int {
                    'port_c_scope_23060: {
                        CGlobals::descH[i as usize] = CGlobals::descS[i as usize];
                        CGlobals::descC[i as usize] = CGlobals::descS[i as usize];
                    }
                    i += 1;
                }
            }
            CGlobals::Ss_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Cs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut dcomplex;
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_22360: {
                    PrintMemory(
                        b"Allocate_Free_Band_Col: is2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ie2\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MP\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ko\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: koS\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: H1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: S1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: CDM1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EDM1\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: ko_op\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::Kspace_grid1 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid2 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_KGrids3\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: T_k_ID\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(2 as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EIGEN_Band\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_ID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: NPROCS_WD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Comm_World_StartID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: MPI_CommWD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: EVec1_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1_Cx as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Ss_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Hs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_Col: Cs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                        'port_c_scope_22396: {
                            PrintMemory(
                                b"Allocate_Free_Band_Col: H_Band_Col\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<dcomplex>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_21736: {
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_21738: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_22249: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            spinmax = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::ko as *mut ::core::ffi::c_void);
            free(CGlobals::koS as *mut ::core::ffi::c_void);
            free(CGlobals::H1 as *mut ::core::ffi::c_void);
            free(CGlobals::S1 as *mut ::core::ffi::c_void);
            free(CGlobals::CDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::EDM1 as *mut ::core::ffi::c_void);
            'port_c_scope_21754: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_22107: {
                        'port_c_scope_22108: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_22123: {
                                    free(*(*CGlobals::k_op.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::k_op.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::k_op as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            'port_c_scope_21760: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_22055: {
                        free(*CGlobals::T_k_ID.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::T_k_ID as *mut ::core::ffi::c_void);
            'port_c_scope_21762: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_21997: {
                        'port_c_scope_21998: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_22014: {
                                    free(
                                        *(*CGlobals::EIGEN_Band.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::EIGEN_Band.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::EIGEN_Band as *mut ::core::ffi::c_void);
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_21948: {
                    'port_c_scope_21949: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_21961: {
                                free(*CGlobals::H_Band_Col.offset(j as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            j += 1;
                        }
                    }
                    free(CGlobals::H_Band_Col as *mut ::core::ffi::c_void);
                }
            }
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::NPROCS_ID2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD2 as *mut ::core::ffi::c_void);
            'port_c_scope_21772: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_21868: {
                        free(*CGlobals::EVec1_Cx.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Cx as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World1 <= numprocs0 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Ss_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs_Cx as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle2);
            Cblacs_gridexit(CGlobals::ictxt2);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Band_NonCol(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1_Cx: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_18702: {
            spinmax = 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_18706: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_21645: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = 2 as ::core::ffi::c_int * CGlobals::n;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ko = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::koS = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::ko_noncol = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::H1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::k_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Kspace_grid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_18721: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_21404: {
                        let fresh22 = &raw mut *CGlobals::k_op.offset(i as isize);
                        *fresh22 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Kspace_grid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_21406: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_21410: {
                                    let fresh23 = &raw mut *(*CGlobals::k_op.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh23 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Kspace_grid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_18722: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_21349: {
                        'port_c_scope_21350: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_21354: {
                                    'port_c_scope_21355: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_21359: {
                                                *(*(*CGlobals::k_op.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = -(999 as ::core::ffi::c_int);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_18723: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_21186: {
                        'port_c_scope_21187: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_21191: {
                                    'port_c_scope_21192: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_21196: {
                                                if *(*(*CGlobals::k_op.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize)
                                                    == -(999 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_21199: {
                                                        k_inversion(
                                                            i,
                                                            j,
                                                            k,
                                                            CGlobals::Kspace_grid1,
                                                            CGlobals::Kspace_grid2,
                                                            CGlobals::Kspace_grid3,
                                                            &raw mut ii,
                                                            &raw mut ij,
                                                            &raw mut ik,
                                                        );
                                                        if i == ii && j == ij && k == ik {
                                                            'port_c_scope_21203: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_21204: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                                *(*(*CGlobals::k_op
                                                                    .offset(ii as isize))
                                                                .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    1 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::T_knum = 0 as ::core::ffi::c_int;
            'port_c_scope_18725: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_21124: {
                        'port_c_scope_21125: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_21129: {
                                    'port_c_scope_21130: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::Kspace_grid3 {
                                            'port_c_scope_21134: {
                                                if (0 as ::core::ffi::c_int)
                                                    < *(*(*CGlobals::k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                {
                                                    'port_c_scope_21137: {
                                                        CGlobals::T_knum += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::global_T_knum = CGlobals::T_knum;
            CGlobals::T_KGrids1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_KGrids3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::T_k_op = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::T_knum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::T_k_ID = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_18732: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_21039: {
                        let fresh24 = &raw mut *CGlobals::T_k_ID.offset(i as isize);
                        *fresh24 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::EIGEN_Band = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinmax as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_18734: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_20933: {
                        let fresh25 = &raw mut *CGlobals::EIGEN_Band.offset(i as isize);
                        *fresh25 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::T_knum as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_20935: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_20939: {
                                    let fresh26 = &raw mut *(*CGlobals::EIGEN_Band
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh26 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::n2 + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_20941: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::n2 + 1 as ::core::ffi::c_int {
                                            *(*(*CGlobals::EIGEN_Band.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize) = 1.0e+5f64;
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_20877: {
                    CGlobals::S_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_20879: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_20883: {
                                let fresh27 = &raw mut *CGlobals::S_Band.offset(i as isize);
                                *fresh27 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            if CGlobals::T_knum <= numprocs1 {
                CGlobals::Num_Comm_World2 = CGlobals::T_knum;
            } else {
                CGlobals::Num_Comm_World2 = numprocs1;
            }
            CGlobals::NPROCS_ID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD2 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World2 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                myid1,
                numprocs1,
                CGlobals::Num_Comm_World2,
                &raw mut CGlobals::myworld2,
                CGlobals::MPI_CommWD2,
                CGlobals::NPROCS_ID2,
                CGlobals::Comm_World2,
                CGlobals::NPROCS_WD2,
                CGlobals::Comm_World_StartID2,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
                &raw mut myid2,
            );
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            let mut n3: ::core::ffi::c_int = 0;
            n3 = CGlobals::n2;
            av_num = n3 as ::core::ffi::c_double / numprocs2 as ::core::ffi::c_double;
            ke = (av_num * (myid2 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid2 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid1 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid1 == numprocs2 - 1 as ::core::ffi::c_int {
                ke = n3;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Cx = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(spinmax as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_18763: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_20544: {
                        let fresh28 = &raw mut *CGlobals::EVec1_Cx.offset(spin as isize);
                        *fresh28 = malloc(
                            (::core::mem::size_of::<dcomplex>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(n3 as size_t),
                        ) as *mut dcomplex;
                    }
                    spin += 1;
                }
            }
            size_EVec1_Cx = spinmax * k * n3;
            CGlobals::np_cols = sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs2 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::n
                || nblk_m * CGlobals::np_cols > CGlobals::n)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_20461: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid2 / CGlobals::np_cols;
            CGlobals::my_pcol = myid2 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle2 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize));
            CGlobals::ictxt2 = CGlobals::bhandle2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            CGlobals::Cs_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs11_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs12_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            CGlobals::Hs22_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt2,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            let mut nblk_m2: ::core::ffi::c_int = 0;
            CGlobals::np_cols2 = sqrt(numprocs2 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs2 % CGlobals::np_cols2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols2 -= 1;
                if !(CGlobals::np_cols2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows2 = numprocs2 / CGlobals::np_cols2;
            nblk_m2 = CGlobals::NBLK;
            while (nblk_m2 * CGlobals::np_rows2 > CGlobals::n2
                || nblk_m2 * CGlobals::np_cols2 > CGlobals::n2)
                && nblk_m2 > 1 as ::core::ffi::c_int
            {
                'port_c_scope_20066: {
                    nblk_m2 /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m2 < 1 as ::core::ffi::c_int {
                nblk_m2 = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow2 = myid2 / CGlobals::np_cols2;
            CGlobals::my_pcol2 = myid2 % CGlobals::np_cols2;
            CGlobals::na_rows2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_prow2,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows2,
            );
            CGlobals::na_cols2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_pcol2,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols2,
            );
            CGlobals::bhandle1_2 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize));
            CGlobals::ictxt1_2 = CGlobals::bhandle1_2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows2,
                CGlobals::np_cols2,
            );
            CGlobals::Hs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            CGlobals::Ss2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize),
            );
            CGlobals::Cs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max2 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max2 as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            if CGlobals::GB_switch != 0 {
                'port_c_scope_19651: {
                    CGlobals::koSU = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::koSL = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::SU_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_19655: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_19708: {
                                let fresh29 = &raw mut *CGlobals::SU_Band.offset(i as isize);
                                *fresh29 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                    CGlobals::SL_Band = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_19657: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_19661: {
                                let fresh30 = &raw mut *CGlobals::SL_Band.offset(i as isize);
                                *fresh30 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        (CGlobals::n + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_18822: {
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: is2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MP\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: koS\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko_noncol\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: H1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: S1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: ko_op\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::Kspace_grid1 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid2 as usize)
                            .wrapping_mul(CGlobals::Kspace_grid3 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_KGrids3\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: T_k_ID\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(2 as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: EIGEN_Band\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::T_knum as usize)
                            .wrapping_mul((CGlobals::n2 + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_ID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: NPROCS_WD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Comm_World_StartID2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: MPI_CommWD2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: EVec1_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1_Cx as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Ss_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Cs_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs11_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs12_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs22_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Hs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Ss2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Band_NonCol: Cs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::GB_switch != 0 {
                        'port_c_scope_18863: {
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: koSU\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: koSL\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: SU_Band\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                            PrintMemory(
                                b"Allocate_Free_Band_NonCol: SL_Band\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_18003: {
            spinmax = 1 as ::core::ffi::c_int;
            CGlobals::Num_Comm_World1 = 1 as ::core::ffi::c_int;
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_18007: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_18661: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::ko as *mut ::core::ffi::c_void);
            free(CGlobals::koS as *mut ::core::ffi::c_void);
            free(CGlobals::ko_noncol as *mut ::core::ffi::c_void);
            free(CGlobals::H1 as *mut ::core::ffi::c_void);
            'port_c_scope_18019: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Kspace_grid1 {
                    'port_c_scope_18542: {
                        'port_c_scope_18543: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Kspace_grid2 {
                                'port_c_scope_18558: {
                                    free(*(*CGlobals::k_op.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::k_op.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::k_op as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            'port_c_scope_18025: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_18485: {
                        free(*CGlobals::T_k_ID.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::T_k_ID as *mut ::core::ffi::c_void);
            'port_c_scope_18027: {
                i = 0 as ::core::ffi::c_int;
                while i < spinmax {
                    'port_c_scope_18425: {
                        'port_c_scope_18426: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::T_knum {
                                'port_c_scope_18441: {
                                    free(
                                        *(*CGlobals::EIGEN_Band.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::EIGEN_Band.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::EIGEN_Band as *mut ::core::ffi::c_void);
            if CGlobals::CDDF_on == 1 as ::core::ffi::c_int {
                'port_c_scope_18377: {
                    'port_c_scope_18378: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_18389: {
                                free(*CGlobals::S_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::S_Band as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::Ss_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs11_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs12_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Hs22_Cx as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle2);
            Cblacs_gridexit(CGlobals::ictxt2);
            free(CGlobals::Hs2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Ss2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs2_Cx as *mut ::core::ffi::c_void);
            if CGlobals::bhandle2 != CGlobals::bhandle1_2 {
                Cfree_blacs_system_handle(CGlobals::bhandle1_2);
            }
            Cblacs_gridexit(CGlobals::ictxt1_2);
            'port_c_scope_18043: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinmax {
                    'port_c_scope_18266: {
                        free(*CGlobals::EVec1_Cx.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Cx as *mut ::core::ffi::c_void);
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD2.offset(CGlobals::myworld2 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID2 as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World2 <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            if CGlobals::GB_switch != 0 {
                'port_c_scope_18060: {
                    free(CGlobals::koSU as *mut ::core::ffi::c_void);
                    free(CGlobals::koSL as *mut ::core::ffi::c_void);
                    'port_c_scope_18063: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_18110: {
                                free(*CGlobals::SU_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::SU_Band as *mut ::core::ffi::c_void);
                    'port_c_scope_18065: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::n + 1 as ::core::ffi::c_int {
                            'port_c_scope_18077: {
                                free(*CGlobals::SL_Band.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::SL_Band as *mut ::core::ffi::c_void);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Cluster_Col(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16100: {
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_16102: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_17418: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = CGlobals::n * 2 as ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::CDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Work1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::EDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_17274: {
                    CGlobals::PDM1 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::size_H1 as size_t),
                    ) as *mut ::core::ffi::c_double;
                }
            }
            CGlobals::ko_col = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_16115: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                    'port_c_scope_17199: {
                        let fresh19 = &raw mut *CGlobals::ko_col.offset(i as isize);
                        *fresh19 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul((CGlobals::n + 2 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_17201: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::n + 1 as ::core::ffi::c_int {
                                'port_c_scope_17205: {
                                    *(*CGlobals::ko_col.offset(i as isize)).offset(j as isize) =
                                        1.0e+5f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Num_Comm_World1 = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            av_num = CGlobals::n as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            ke = (av_num * (myid1 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid1 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid1 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid1 == numprocs1 - 1 as ::core::ffi::c_int {
                ke = CGlobals::n;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Re = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_16134: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_16962: {
                        let fresh20 = &raw mut *CGlobals::EVec1_Re.offset(spin as isize);
                        *fresh20 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(CGlobals::n as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            size_EVec1 = (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) * k * CGlobals::n;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::np_cols = sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs1 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::n
                || nblk_m * CGlobals::np_cols > CGlobals::n)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_16855: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid1 / CGlobals::np_cols;
            CGlobals::my_pcol = myid1 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle1 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize));
            CGlobals::ictxt1 = CGlobals::bhandle1;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Hs_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
            );
            CGlobals::Cs_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut ::core::ffi::c_double;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_16168: {
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: MP\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: CDM1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Work1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: EDM1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::cal_partial_charge != 0 {
                        'port_c_scope_16410: {
                            PrintMemory(
                                b"Allocate_Free_Cluster_Col: PDM1\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul(CGlobals::size_H1 as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: ko_col\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul((CGlobals::n + 2 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: EVec1_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: is2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Ss_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Hs_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Cs_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_15846: {
            Cfree_blacs_system_handle(CGlobals::bhandle1);
            Cblacs_gridexit(CGlobals::ictxt1);
            free(CGlobals::Cs_Re as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Re as *mut ::core::ffi::c_void);
            free(CGlobals::Ss_Re as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            'port_c_scope_15854: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_16031: {
                        free(*CGlobals::EVec1_Re.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Re as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World1 <= numprocs0 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            'port_c_scope_15862: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                    'port_c_scope_15943: {
                        free(*CGlobals::ko_col.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::ko_col as *mut ::core::ffi::c_void);
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_15923: {
                    free(CGlobals::PDM1 as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::EDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::Work1 as *mut ::core::ffi::c_void);
            free(CGlobals::CDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Cluster_NonCol(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut size_EVec1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13983: {
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_13985: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_15616: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = CGlobals::n * 2 as ::core::ffi::c_int;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ko_noncol = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_13995: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::n + 1 as ::core::ffi::c_int {
                    'port_c_scope_15483: {
                        *CGlobals::ko_noncol.offset(j as isize) = 1.0e+5f64;
                    }
                    j += 1;
                }
            }
            CGlobals::size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::CDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Work1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            av_num = (CGlobals::n * 2 as ::core::ffi::c_int) as ::core::ffi::c_double
                / numprocs0 as ::core::ffi::c_double;
            ke = (av_num * (myid0 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid0 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid0 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid0 == numprocs0 - 1 as ::core::ffi::c_int {
                ke = CGlobals::n * 2 as ::core::ffi::c_int;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_NonCol = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(k as size_t)
                    .wrapping_mul(CGlobals::n as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut dcomplex;
            size_EVec1 = k * CGlobals::n * 2 as ::core::ffi::c_int;
            CGlobals::np_cols = sqrt(numprocs0 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs0 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs0 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::n
                || nblk_m * CGlobals::np_cols > CGlobals::n)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_15265: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid0 / CGlobals::np_cols;
            CGlobals::my_pcol = myid0 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle1 = Csys2blacs_handle(CGlobals::mpi_comm_level1);
            CGlobals::ictxt1 = CGlobals::bhandle1;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::rHs11_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::rHs12_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::rHs22_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::iHs11_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::iHs12_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::iHs22_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::Cs_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut ::core::ffi::c_double;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n,
                &raw mut CGlobals::n,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            CGlobals::np_cols2 = sqrt(numprocs0 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs0 % CGlobals::np_cols2 == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols2 -= 1;
                if !(CGlobals::np_cols2 >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows2 = numprocs0 / CGlobals::np_cols2;
            nblk_m2 = CGlobals::NBLK;
            while (nblk_m2 * CGlobals::np_rows2 > CGlobals::n2
                || nblk_m2 * CGlobals::np_cols2 > CGlobals::n2)
                && nblk_m2 > 1 as ::core::ffi::c_int
            {
                'port_c_scope_14842: {
                    nblk_m2 /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m2 < 1 as ::core::ffi::c_int {
                nblk_m2 = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow2 = myid0 / CGlobals::np_cols2;
            CGlobals::my_pcol2 = myid0 % CGlobals::np_cols2;
            CGlobals::na_rows2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_prow2,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows2,
            );
            CGlobals::na_cols2 = numroc_(
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::my_pcol2,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols2,
            );
            CGlobals::bhandle1_2 = Csys2blacs_handle(CGlobals::mpi_comm_level1);
            CGlobals::ictxt1_2 = CGlobals::bhandle1_2;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1_2,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows2,
                CGlobals::np_cols2,
            );
            CGlobals::Hs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            CGlobals::Ss2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows2 as size_t)
                    .wrapping_mul(CGlobals::na_cols2 as size_t),
            ) as *mut dcomplex;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols2 as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max2 as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::Cs2_Cx = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max2 as size_t)
                    .wrapping_mul(CGlobals::na_cols_max2 as size_t),
            ) as *mut dcomplex;
            descinit_(
                &raw mut CGlobals::descH2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descS2 as *mut ::core::ffi::c_int,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::n2,
                &raw mut CGlobals::nblk2,
                &raw mut CGlobals::nblk2,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1_2,
                &raw mut CGlobals::na_rows2,
                &raw mut info,
            );
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_14066: {
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: is2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: MP\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: ko_col\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((CGlobals::n + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: CDM1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Work1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: EVec1_NonCol\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Ss_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: rHs11_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: rHs12_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: rHs22_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: iHs11_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: iHs12_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: iHs22_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Cs_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Hs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Ss2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows2 as usize)
                            .wrapping_mul(CGlobals::na_cols2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col: Cs2_Cx\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max2 as usize)
                            .wrapping_mul(CGlobals::na_cols_max2 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_13764: {
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::ko_noncol as *mut ::core::ffi::c_void);
            free(CGlobals::CDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::Work1 as *mut ::core::ffi::c_void);
            free(CGlobals::EVec1_NonCol as *mut ::core::ffi::c_void);
            free(CGlobals::Ss_Re as *mut ::core::ffi::c_void);
            free(CGlobals::rHs11_Re as *mut ::core::ffi::c_void);
            free(CGlobals::rHs12_Re as *mut ::core::ffi::c_void);
            free(CGlobals::rHs22_Re as *mut ::core::ffi::c_void);
            free(CGlobals::iHs11_Re as *mut ::core::ffi::c_void);
            free(CGlobals::iHs12_Re as *mut ::core::ffi::c_void);
            free(CGlobals::iHs22_Re as *mut ::core::ffi::c_void);
            free(CGlobals::Cs_Re as *mut ::core::ffi::c_void);
            Cfree_blacs_system_handle(CGlobals::bhandle1);
            Cblacs_gridexit(CGlobals::ictxt1);
            free(CGlobals::Hs2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Ss2_Cx as *mut ::core::ffi::c_void);
            free(CGlobals::Cs2_Cx as *mut ::core::ffi::c_void);
            if CGlobals::bhandle1 != CGlobals::bhandle1_2 {
                Cfree_blacs_system_handle(CGlobals::bhandle1_2);
            }
            Cblacs_gridexit(CGlobals::ictxt1_2);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_Cluster_Col_LNO(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut info: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut nblk_m: ::core::ffi::c_int = 0;
    let mut nblk_m2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_EVec1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_31537: {
            CGlobals::n = 0 as ::core::ffi::c_int;
            'port_c_scope_31539: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_32882: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::n2 = CGlobals::n * 2 as ::core::ffi::c_int;
            CGlobals::TNum_LNOs = 0 as ::core::ffi::c_int;
            'port_c_scope_31542: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_32842: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        CGlobals::TNum_LNOs += *CGlobals::LNOs_Num_predefined.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::order_GA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::My_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_NZeros = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SP_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::size_H1 = Get_OneD_HS_Col(
                0 as ::core::ffi::c_int,
                *CGlobals::H.offset(0 as ::core::ffi::c_int as isize),
                &raw mut tmp,
                CGlobals::MP,
                CGlobals::order_GA,
                CGlobals::My_NZeros,
                CGlobals::SP_NZeros,
                CGlobals::SP_Atoms,
            );
            CGlobals::CDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Work1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::EDM1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::size_H1 as size_t),
            ) as *mut ::core::ffi::c_double;
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_32704: {
                    CGlobals::PDM1 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::size_H1 as size_t),
                    ) as *mut ::core::ffi::c_double;
                }
            }
            CGlobals::ko_col = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_31554: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                    'port_c_scope_32658: {
                        let fresh38 = &raw mut *CGlobals::ko_col.offset(i as isize);
                        *fresh38 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::TNum_LNOs + 2 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Num_Comm_World1 = CGlobals::SpinP_switch + 1 as ::core::ffi::c_int;
            CGlobals::NPROCS_ID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs0 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NPROCS_WD1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Comm_World_StartID1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MPI_CommWD1 = malloc(
                (::core::mem::size_of::<MPI_Comm>() as size_t)
                    .wrapping_mul(CGlobals::Num_Comm_World1 as size_t),
            ) as *mut MPI_Comm;
            Make_Comm_Worlds(
                CGlobals::mpi_comm_level1,
                myid0,
                numprocs0,
                CGlobals::Num_Comm_World1,
                &raw mut CGlobals::myworld1,
                CGlobals::MPI_CommWD1,
                CGlobals::NPROCS_ID1,
                CGlobals::Comm_World1,
                CGlobals::NPROCS_WD1,
                CGlobals::Comm_World_StartID1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
                &raw mut myid1,
            );
            let mut av_num: ::core::ffi::c_double = 0.;
            let mut ke: ::core::ffi::c_int = 0;
            let mut ks: ::core::ffi::c_int = 0;
            av_num =
                CGlobals::TNum_LNOs as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            ke = (av_num * (myid1 + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            ks = (av_num * myid1 as ::core::ffi::c_double) as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
            if myid1 == 0 as ::core::ffi::c_int {
                ks = 1 as ::core::ffi::c_int;
            }
            if myid1 == numprocs1 - 1 as ::core::ffi::c_int {
                ke = CGlobals::TNum_LNOs;
            }
            k = ke - ks + 2 as ::core::ffi::c_int;
            CGlobals::EVec1_Re = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_31573: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_32435: {
                        let fresh39 = &raw mut *CGlobals::EVec1_Re.offset(spin as isize);
                        *fresh39 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(k as size_t)
                                .wrapping_mul(CGlobals::TNum_LNOs as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            size_EVec1 =
                (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) * k * CGlobals::TNum_LNOs;
            CGlobals::is2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ie2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs1 as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::np_cols = sqrt(numprocs1 as ::core::ffi::c_float as ::core::ffi::c_double)
                as ::core::ffi::c_int;
            while !(numprocs1 % CGlobals::np_cols == 0 as ::core::ffi::c_int) {
                CGlobals::np_cols -= 1;
                if !(CGlobals::np_cols >= 2 as ::core::ffi::c_int) {
                    break;
                }
            }
            CGlobals::np_rows = numprocs1 / CGlobals::np_cols;
            nblk_m = CGlobals::NBLK;
            while (nblk_m * CGlobals::np_rows > CGlobals::TNum_LNOs
                || nblk_m * CGlobals::np_cols > CGlobals::TNum_LNOs)
                && nblk_m > 1 as ::core::ffi::c_int
            {
                'port_c_scope_32328: {
                    nblk_m /= 2 as ::core::ffi::c_int;
                }
            }
            if nblk_m < 1 as ::core::ffi::c_int {
                nblk_m = 1 as ::core::ffi::c_int;
            }
            MPI_Allreduce(
                &raw mut nblk_m as *const ::core::ffi::c_void,
                &raw mut CGlobals::nblk as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_min as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::my_prow = myid1 / CGlobals::np_cols;
            CGlobals::my_pcol = myid1 % CGlobals::np_cols;
            CGlobals::na_rows = numroc_(
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_prow,
                &raw mut ZERO,
                &raw mut CGlobals::np_rows,
            );
            CGlobals::na_cols = numroc_(
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::my_pcol,
                &raw mut ZERO,
                &raw mut CGlobals::np_cols,
            );
            CGlobals::bhandle1 =
                Csys2blacs_handle(*CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize));
            CGlobals::ictxt1 = CGlobals::bhandle1;
            Cblacs_gridinit(
                &raw mut CGlobals::ictxt1,
                b"Row\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                CGlobals::np_rows,
                CGlobals::np_cols,
            );
            CGlobals::Ss_LNO_Re = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_31592: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_32174: {
                        let fresh40 = &raw mut *CGlobals::Ss_LNO_Re.offset(spin as isize);
                        *fresh40 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::na_rows as size_t)
                                .wrapping_mul(CGlobals::na_cols as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            CGlobals::Hs_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows as size_t)
                    .wrapping_mul(CGlobals::na_cols as size_t),
            ) as *mut ::core::ffi::c_double;
            MPI_Allreduce(
                &raw mut CGlobals::na_rows as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_rows_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
            );
            MPI_Allreduce(
                &raw mut CGlobals::na_cols as *const ::core::ffi::c_void,
                &raw mut CGlobals::na_cols_max as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                *CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize),
            );
            CGlobals::Cs_Re = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::na_rows_max as size_t)
                    .wrapping_mul(CGlobals::na_cols_max as size_t),
            ) as *mut ::core::ffi::c_double;
            descinit_(
                &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            descinit_(
                &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::TNum_LNOs,
                &raw mut CGlobals::nblk,
                &raw mut CGlobals::nblk,
                &raw mut ZERO,
                &raw mut ZERO,
                &raw mut CGlobals::ictxt1,
                &raw mut CGlobals::na_rows,
                &raw mut info,
            );
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_31608: {
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: MP\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: order_GA\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize).wrapping_mul(
                            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: My_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: SP_NZeros\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: SP_Atoms\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: CDM1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Work1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: EDM1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::size_H1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    if CGlobals::cal_partial_charge != 0 {
                        'port_c_scope_31848: {
                            PrintMemory(
                                b"Allocate_Free_Cluster_Col_LNO: PDM1\0" as *const u8
                                    as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                                    .wrapping_mul(CGlobals::size_H1 as usize)
                                    as ::core::ffi::c_long,
                                ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            );
                        }
                    }
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: ko_col\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul((CGlobals::n + 2 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: NPROCS_ID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Comm_World1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs0 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: NPROCS_WD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Comm_World_StartID1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: MPI_CommWD1\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<MPI_Comm>() as usize)
                            .wrapping_mul(CGlobals::Num_Comm_World1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: EVec1_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<dcomplex>() as usize)
                            .wrapping_mul(size_EVec1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: is2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul(numprocs1 as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Ss_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Hs_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows as usize)
                            .wrapping_mul(CGlobals::na_cols as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_Cluster_Col_LNO: Cs_Re\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::na_rows_max as usize)
                            .wrapping_mul(CGlobals::na_cols_max as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_31268: {
            Cfree_blacs_system_handle(CGlobals::bhandle1);
            Cblacs_gridexit(CGlobals::ictxt1);
            free(CGlobals::Cs_Re as *mut ::core::ffi::c_void);
            free(CGlobals::Hs_Re as *mut ::core::ffi::c_void);
            'port_c_scope_31273: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_31488: {
                        free(*CGlobals::Ss_LNO_Re.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::Ss_LNO_Re as *mut ::core::ffi::c_void);
            free(CGlobals::ie2 as *mut ::core::ffi::c_void);
            free(CGlobals::is2 as *mut ::core::ffi::c_void);
            'port_c_scope_31277: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_31442: {
                        free(*CGlobals::EVec1_Re.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::EVec1_Re as *mut ::core::ffi::c_void);
            if CGlobals::Num_Comm_World1 <= numprocs0 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1.offset(CGlobals::myworld1 as isize) as *mut MPI_Comm
                );
            }
            free(CGlobals::MPI_CommWD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1 as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1 as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID1 as *mut ::core::ffi::c_void);
            'port_c_scope_31285: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                    'port_c_scope_31363: {
                        free(*CGlobals::ko_col.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::ko_col as *mut ::core::ffi::c_void);
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_31345: {
                    free(CGlobals::PDM1 as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::EDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::Work1 as *mut ::core::ffi::c_void);
            free(CGlobals::CDM1 as *mut ::core::ffi::c_void);
            free(CGlobals::SP_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::SP_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::My_NZeros as *mut ::core::ffi::c_void);
            free(CGlobals::order_GA as *mut ::core::ffi::c_void);
            free(CGlobals::MP as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_NEGF_NonCol(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_17809: {
            n = 0 as ::core::ffi::c_int;
            'port_c_scope_17811: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_17939: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::koS = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::S_Band = malloc(
                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut dcomplex;
            'port_c_scope_17814: {
                i = 0 as ::core::ffi::c_int;
                while i < n + 1 as ::core::ffi::c_int {
                    'port_c_scope_17878: {
                        let fresh21 = &raw mut *CGlobals::S_Band.offset(i as isize);
                        *fresh21 = malloc(
                            (::core::mem::size_of::<dcomplex>() as size_t)
                                .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut dcomplex;
                    }
                    i += 1;
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_17823: {
                    PrintMemory(
                        b"Allocate_Free_NEGF_NonCol: koS\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul((n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_NEGF_NonCol: ie2\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                            .wrapping_mul((n + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul((n + 1 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_17724: {
            n = 0 as ::core::ffi::c_int;
            'port_c_scope_17726: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_17774: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        n += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            free(CGlobals::koS as *mut ::core::ffi::c_void);
            'port_c_scope_17728: {
                i = 0 as ::core::ffi::c_int;
                while i < n + 1 as ::core::ffi::c_int {
                    'port_c_scope_17740: {
                        free(*CGlobals::S_Band.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::S_Band as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_GridData(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12756: {
            CGlobals::ReVk = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_12758: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::My_Max_NumGridB {
                    *CGlobals::ReVk.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            CGlobals::ImVk = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_12760: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::My_Max_NumGridB {
                    *CGlobals::ImVk.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            {
                'port_c_scope_12962: {
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        spinmax = 1 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        spinmax = 2 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        spinmax = 3 as ::core::ffi::c_int;
                    }
                    CGlobals::ReRhoAtomk = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_12965: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::My_Max_NumGridB {
                            *CGlobals::ReRhoAtomk.offset(i as isize) = 0.0f64;
                            i += 1;
                        }
                    }
                    CGlobals::ImRhoAtomk = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_12967: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::My_Max_NumGridB {
                            *CGlobals::ImRhoAtomk.offset(i as isize) = 0.0f64;
                            i += 1;
                        }
                    }
                    CGlobals::ReRhok = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12969: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13238: {
                                let fresh13 = &raw mut *CGlobals::ReRhok.offset(m as isize);
                                *fresh13 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(spinmax as size_t),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13240: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_13244: {
                                            let fresh14 = &raw mut *(*CGlobals::ReRhok
                                                .offset(m as isize))
                                            .offset(spin as isize);
                                            *fresh14 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::My_Max_NumGridB as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_13246: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::My_Max_NumGridB {
                                                    *(*(*CGlobals::ReRhok.offset(m as isize))
                                                        .offset(spin as isize))
                                                    .offset(i as isize) = 0.0f64;
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            m += 1;
                        }
                    }
                    CGlobals::ImRhok = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12971: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13132: {
                                let fresh15 = &raw mut *CGlobals::ImRhok.offset(m as isize);
                                *fresh15 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(spinmax as size_t),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13134: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_13138: {
                                            let fresh16 = &raw mut *(*CGlobals::ImRhok
                                                .offset(m as isize))
                                            .offset(spin as isize);
                                            *fresh16 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::My_Max_NumGridB as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_13140: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::My_Max_NumGridB {
                                                    *(*(*CGlobals::ImRhok.offset(m as isize))
                                                        .offset(spin as isize))
                                                    .offset(i as isize) = 0.0f64;
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            m += 1;
                        }
                    }
                    CGlobals::Residual_ReRhok = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(spinmax as size_t),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12973: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_13056: {
                                let fresh17 =
                                    &raw mut *CGlobals::Residual_ReRhok.offset(spin as isize);
                                *fresh17 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t)
                                        .wrapping_mul(
                                            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_13058: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::My_NumGridB_CB
                                        * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                    {
                                        *(*CGlobals::Residual_ReRhok.offset(spin as isize))
                                            .offset(i as isize) = 0.0f64;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    CGlobals::Residual_ImRhok = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(spinmax as size_t),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12975: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_12979: {
                                let fresh18 =
                                    &raw mut *CGlobals::Residual_ImRhok.offset(spin as isize);
                                *fresh18 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(CGlobals::My_NumGridB_CB as size_t)
                                        .wrapping_mul(
                                            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_12981: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::My_NumGridB_CB
                                        * CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize]
                                    {
                                        *(*CGlobals::Residual_ImRhok.offset(spin as isize))
                                            .offset(i as isize) = 0.0f64;
                                        i += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            }
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_12770: {
                    PrintMemory(
                        b"Allocate_Free_GridData: ReVk\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImVk\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ReRhoAtomk\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImRhoAtomk\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ReRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: ImRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_Max_NumGridB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: Residual_ReRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_NumGridB_CB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_GridData: Residual_ImRhok\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(spinmax as usize)
                            .wrapping_mul(CGlobals::My_NumGridB_CB as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_12488: {
            free(CGlobals::ReVk as *mut ::core::ffi::c_void);
            free(CGlobals::ImVk as *mut ::core::ffi::c_void);
            if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            {
                'port_c_scope_12493: {
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        spinmax = 1 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        spinmax = 2 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        spinmax = 3 as ::core::ffi::c_int;
                    }
                    free(CGlobals::ReRhoAtomk as *mut ::core::ffi::c_void);
                    free(CGlobals::ImRhoAtomk as *mut ::core::ffi::c_void);
                    'port_c_scope_12497: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12639: {
                                'port_c_scope_12640: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_12655: {
                                            free(
                                                *(*CGlobals::ReRhok.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ReRhok.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ReRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_12499: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12577: {
                                'port_c_scope_12578: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_12594: {
                                            free(
                                                *(*CGlobals::ImRhok.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ImRhok.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ImRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_12501: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_12547: {
                                free(*CGlobals::Residual_ReRhok.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ReRhok as *mut ::core::ffi::c_void);
                    'port_c_scope_12503: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_12515: {
                                free(*CGlobals::Residual_ImRhok.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ImRhok as *mut ::core::ffi::c_void);
                }
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Allocate_Free_OrbOpt(mut todo_flag: ::core::ffi::c_int) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut dim_H: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if todo_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_11585: {
            CGlobals::His_CntCoes = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as size_t,
                    ),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11587: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_12340: {
                        let fresh0 = &raw mut *CGlobals::His_CntCoes.offset(k as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12342: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::Matomnum {
                                'port_c_scope_12346: {
                                    let fresh1 = &raw mut *(*CGlobals::His_CntCoes
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12348: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_12352: {
                                                let fresh2 = &raw mut *(*(*CGlobals::His_CntCoes
                                                    .offset(k as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                *fresh2 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            CGlobals::His_D_CntCoes = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as size_t,
                    ),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11589: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_12213: {
                        let fresh3 = &raw mut *CGlobals::His_D_CntCoes.offset(k as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12215: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::Matomnum {
                                'port_c_scope_12219: {
                                    let fresh4 = &raw mut *(*CGlobals::His_D_CntCoes
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12221: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_12225: {
                                                let fresh5 =
                                                    &raw mut *(*(*CGlobals::His_D_CntCoes
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                *fresh5 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            CGlobals::His_CntCoes_Species = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as size_t,
                    ),
            )
                as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11591: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_12086: {
                        let fresh6 = &raw mut *CGlobals::His_CntCoes_Species.offset(k as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12088: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::SpeciesNum {
                                'port_c_scope_12092: {
                                    let fresh7 = &raw mut *(*CGlobals::His_CntCoes_Species
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12094: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_12098: {
                                                let fresh8 =
                                                    &raw mut *(*(*CGlobals::His_CntCoes_Species
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            CGlobals::His_D_CntCoes_Species = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as size_t,
                    ),
            )
                as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11593: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_11959: {
                        let fresh9 = &raw mut *CGlobals::His_D_CntCoes_Species.offset(k as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11961: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::SpeciesNum {
                                'port_c_scope_11965: {
                                    let fresh10 = &raw mut *(*CGlobals::His_D_CntCoes_Species
                                        .offset(k as isize))
                                    .offset(i as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11967: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11971: {
                                                let fresh11 =
                                                    &raw mut *(*(*CGlobals::His_D_CntCoes_Species
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                *fresh11 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            dim_H = 0 as ::core::ffi::c_int;
            'port_c_scope_11595: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_11903: {
                        'port_c_scope_11904: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_11908: {
                                    'port_c_scope_11909: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_11913: {
                                                dim_H += 1;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            CGlobals::OrbOpt_Hessian = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((dim_H + 2 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11597: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H + 2 as ::core::ffi::c_int {
                    'port_c_scope_11855: {
                        let fresh12 = &raw mut *CGlobals::OrbOpt_Hessian.offset(i as isize);
                        *fresh12 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul((dim_H + 2 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::His_OrbOpt_Etot = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
                'port_c_scope_11607: {
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: His_CntCoes\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as usize,
                            )
                            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize,
                            ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: His_D_CntCoes\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as usize,
                            )
                            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize,
                            ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: His_CntCoes_Species\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as usize,
                            )
                            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize,
                            ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: His_D_CntCoes_Species\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul(
                                (CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int) as usize,
                            )
                            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize,
                            )
                            .wrapping_mul(
                                CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize,
                            ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: OrbOpt_Hessian\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                            .wrapping_mul((dim_H + 2 as ::core::ffi::c_int) as usize)
                            .wrapping_mul((dim_H + 2 as ::core::ffi::c_int) as usize)
                            as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                    PrintMemory(
                        b"Allocate_Free_OrbOpt: His_OrbOpt_Etot\0" as *const u8
                            as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(
                            (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as usize,
                        ) as ::core::ffi::c_long,
                        ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    );
                }
            }
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    if todo_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_11078: {
            'port_c_scope_11079: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_11495: {
                        'port_c_scope_11496: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::Matomnum {
                                'port_c_scope_11511: {
                                    'port_c_scope_11512: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11531: {
                                                free(
                                                    *(*(*CGlobals::His_CntCoes.offset(k as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::His_CntCoes.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::His_CntCoes.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::His_CntCoes as *mut ::core::ffi::c_void);
            'port_c_scope_11081: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_11398: {
                        'port_c_scope_11399: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::Matomnum {
                                'port_c_scope_11414: {
                                    'port_c_scope_11415: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11434: {
                                                free(
                                                    *(*(*CGlobals::His_D_CntCoes
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::His_D_CntCoes.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(
                            *CGlobals::His_D_CntCoes.offset(k as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    k += 1;
                }
            }
            free(CGlobals::His_D_CntCoes as *mut ::core::ffi::c_void);
            'port_c_scope_11083: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_11302: {
                        'port_c_scope_11303: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::SpeciesNum {
                                'port_c_scope_11318: {
                                    'port_c_scope_11319: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11338: {
                                                free(
                                                    *(*(*CGlobals::His_CntCoes_Species
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::His_CntCoes_Species.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::His_CntCoes_Species.offset(k as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::His_CntCoes_Species as *mut ::core::ffi::c_void);
            'port_c_scope_11085: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::orbitalOpt_History + 1 as ::core::ffi::c_int {
                    'port_c_scope_11204: {
                        'port_c_scope_11205: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= CGlobals::SpeciesNum {
                                'port_c_scope_11221: {
                                    'port_c_scope_11222: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [7 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11241: {
                                                free(
                                                    *(*(*CGlobals::His_D_CntCoes_Species
                                                        .offset(k as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::His_D_CntCoes_Species.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::His_D_CntCoes_Species.offset(k as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::His_D_CntCoes_Species as *mut ::core::ffi::c_void);
            dim_H = 0 as ::core::ffi::c_int;
            'port_c_scope_11088: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_11138: {
                        'port_c_scope_11139: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_11143: {
                                    'port_c_scope_11144: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_11148: {
                                                dim_H += 1;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            'port_c_scope_11089: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H + 2 as ::core::ffi::c_int {
                    'port_c_scope_11110: {
                        free(*CGlobals::OrbOpt_Hessian.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::OrbOpt_Hessian as *mut ::core::ffi::c_void);
            free(CGlobals::His_OrbOpt_Etot as *mut ::core::ffi::c_void);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_min: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_prod: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut GL_NormK: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 104];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Weight: [::core::ffi::c_double; 104];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut ref_diff_charge_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut restart_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut DFT_DATA_PATH: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_file: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_RotMat_for_Real_Func:
            *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Projector_Hybridize_Matrix:
            *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    pub(super) static mut NBLK: ::core::ffi::c_int = 128 as ::core::ffi::c_int;
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx: *mut EXX_t;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_Iter_Band: ::core::ffi::c_int;
    }
    #[no_mangle]
    pub static mut Ss_LNO_Re: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Ss_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Hs_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Cs_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut rHs11_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut rHs12_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iHs22_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut rHs22_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iHs12_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iHs11_Re: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut EDM1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut PDM1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Work1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut CDM1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut EVec1_NonCol: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut EVec1_Re: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut S1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut H1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut EIGEN_Band: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut SP_Atoms: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut SP_NZeros: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut My_NZeros: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut order_GA: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut ie2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut is2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut myworld2: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut n: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut T_knum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut n2: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut size_H1: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut myworld1: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut TNum_LNOs: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null::<MPI_Comm>() as *mut MPI_Comm;
    #[no_mangle]
    pub static mut MPI_CommWD2: *mut MPI_Comm = ::core::ptr::null::<MPI_Comm>() as *mut MPI_Comm;
    #[no_mangle]
    pub static mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Comm_World_StartID2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Num_Comm_World2: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Num_Comm_World1: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut NPROCS_ID1: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut NPROCS_WD1: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Comm_World1: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut NPROCS_ID2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Comm_World2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut NPROCS_WD2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut T_k_ID: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut T_k_op: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut k_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut Hs11_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Hs22_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Hs12_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Ss2_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Hs2_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Cs2_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Cs_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Hs_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut Ss_Cx: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    #[no_mangle]
    pub static mut EVec1_Cx: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut T_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ko_noncol: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut koS: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ko_col: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ko: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut S_Band: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut H_Band_Col: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut ImRhoAtomk: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReRhoAtomk: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ImVk: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReVk: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Residual_ImRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Residual_ReRhok: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ImRhok: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut ReRhok: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_D_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut His_OrbOpt_Etot: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut OrbOpt_Hessian: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut koSL: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut koSU: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut SL_Band: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    #[no_mangle]
    pub static mut SU_Band: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub(super) static mut dUele: ::core::ffi::c_double = 0.;
    unsafe extern "C" {
        pub(super) static mut DMmu: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDMmu: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut flag_export_DM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint_DM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_kpt_DM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DM_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut flag_energy_range_DM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DM_energy_range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut DM_energy_broadening_lower: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_energy_broadening: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_energy_broadening_upper: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_tilde_Beta_upper: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_tilde_Beta_lower: ::core::ffi::c_double;
    }
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
