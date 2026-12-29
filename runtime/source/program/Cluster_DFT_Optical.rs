// Original source: source/Cluster_DFT_Optical.c.
// /**********************************************************************
//   Cluster_DFT_Optical.c:
//
//   Cluster_DFT_Optical.c is a subroutine to calculate optical
//   conductivities and dielectric functions based on a collinear DFT
//
//   Log of Cluster_DFT_Optical.c:
//
//      14/Sep./2018  Released by Yung-Ting Lee
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Overlap_Cluster(
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster_NC(
        RH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        IH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
    );
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    fn Eigen_PReHH(
        MPI_Current_Comm_WD: MPI_Comm,
        ac: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
        bcast_flag: ::core::ffi::c_int,
    );
    fn Eigen_PHH(
        MPI_Current_Comm_WD: MPI_Comm,
        ac: *mut *mut dcomplex,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
        bcast_flag: ::core::ffi::c_int,
    );
    fn BroadCast_ReMatrix(
        MPI_Curret_Comm_WD: MPI_Comm,
        Mat: *mut *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        ie1: *mut ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        stat_send: *mut MPI_Status,
        request_send: *mut MPI_Request,
        request_recv: *mut MPI_Request,
    );
    fn BroadCast_ComplexMatrix(
        MPI_Current_Comm_WD: MPI_Comm,
        Mat: *mut *mut dcomplex,
        n: ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        ie1: *mut ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        stat_send: *mut MPI_Status,
        request_send: *mut MPI_Request,
        request_recv: *mut MPI_Request,
    );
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
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn Calc_NabraMatrixElements();
    fn Set_MPIworld_for_optical(myid: ::core::ffi::c_int, numprocs: ::core::ffi::c_int);
    fn Initialize_optical();
    fn Calc_band_optical_col_1(
        kx: ::core::ffi::c_double,
        ky: ::core::ffi::c_double,
        kz: ::core::ffi::c_double,
        spin_index: ::core::ffi::c_int,
        n: ::core::ffi::c_int,
        EIGEN: *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        fd_dist: *mut ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
    );
    fn Calc_band_optical_noncol_1(
        kx: ::core::ffi::c_double,
        ky: ::core::ffi::c_double,
        kz: ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EIGEN: *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        fd_dist: *mut ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
    );
    fn Calc_optical_col_2(n: ::core::ffi::c_int, sum_weights: ::core::ffi::c_double);
    fn Calc_optical_noncol_2(n: ::core::ffi::c_int, sum_weights: ::core::ffi::c_double);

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
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub type MPI_Request = *mut ompi_request_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ompi_status_public_t {
    pub MPI_SOURCE: ::core::ffi::c_int,
    pub MPI_TAG: ::core::ffi::c_int,
    pub MPI_ERROR: ::core::ffi::c_int,
    pub _cancelled: ::core::ffi::c_int,
    pub _ucount: size_t,
}
pub type MPI_Status = ompi_status_public_t;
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_MAX: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_max).cast();
#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_Optical(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut Cluster_ReCoes: *mut *mut *mut ::core::ffi::c_double,
    mut Cluster_ko: *mut *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut exx: *mut EXX_t,
    mut exx_CDM: *mut *mut *mut *mut dcomplex,
    mut Uexx: *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut time0: ::core::ffi::c_double = 0.;
    if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12428: {
            time0 = Cluster_collinear_Optical(
                mode,
                SCF_iter,
                SpinP_switch,
                Cluster_ReCoes,
                Cluster_ko,
                nh,
                CntOLP,
                CDM,
                EDM,
                exx,
                exx_CDM,
                Uexx,
                Eele0,
                Eele1,
            );
        }
    } else if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_12431: {
            printf(
                b"Spin-orbit coupling is not supported for collinear DFT calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_12434: {
            time0 = Cluster_non_collinear_Optical(
                mode,
                SCF_iter,
                SpinP_switch,
                nh,
                ImNL,
                CntOLP,
                CDM,
                EDM,
                Eele0,
                Eele1,
            );
        }
    }
    return time0;
}
unsafe extern "C" fn Cluster_collinear_Optical(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut C: *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut exx: *mut EXX_t,
    mut exx_CDM: *mut *mut *mut *mut dcomplex,
    mut Uexx: *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut HOMO0: ::core::ffi::c_int = 0;
    let mut HOMO1: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut step: ::core::ffi::c_int = 0;
    let mut wstep: ::core::ffi::c_int = 0;
    let mut nstep: ::core::ffi::c_int = 0;
    let mut istart: ::core::ffi::c_int = 0;
    let mut iend: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut ires: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut time0: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut OneD_Mat1: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut my_sum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut eig: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut res: ::core::ffi::c_double = 0.;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    let mut Name_Angular: [[*mut ::core::ffi::c_char; (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize] = [[::core::ptr::null_mut::<::core::ffi::c_char>();
        (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".EV\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut fd_dist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LCAO: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    Num_Comm_World1 = SpinP_switch + 1 as ::core::ffi::c_int;
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs0 as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs0 as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs0 as size_t))
            as *mut MPI_Request;
    NPROCS_ID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    NPROCS_WD1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World_StartID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut ::core::ffi::c_int;
    MPI_CommWD1 = malloc(
        (::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut MPI_Comm;
    Make_Comm_Worlds(
        CGlobals::mpi_comm_level1,
        myid0,
        numprocs0,
        Num_Comm_World1,
        &raw mut myworld1,
        MPI_CommWD1,
        NPROCS_ID1,
        Comm_World1,
        NPROCS_WD1,
        Comm_World_StartID1,
    );
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_16866: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_21484: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = n + 2 as ::core::ffi::c_int;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    H = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_16870: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_21386: {
                let fresh3 = &raw mut *H.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_21388: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n2 {
                        'port_c_scope_21392: {
                            let fresh4 = &raw mut *(*H.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Calc_NabraMatrixElements();
    Set_MPIworld_for_optical(myid0, numprocs0);
    Initialize_optical();
    fd_dist = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LCAO = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_16880: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < n2 {
            let fresh5 = &raw mut *LCAO.offset(i1 as isize);
            *fresh5 =
                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
                    as *mut dcomplex;
            i1 += 1;
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_21243: {
            time1 = 0.0;
            time2 = 0.0;
            time3 = 0.0;
            time4 = 0.0;
            time5 = 0.0;
            time6 = 0.0;
            time7 = 0.0;
        }
    }

    if SpinP_switch == 0 as ::core::ffi::c_int {
        spin_degeneracy = 2.0f64;
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        spin_degeneracy = 1.0f64;
    }
    TZ = 0.0f64;
    'port_c_scope_16885: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_21191: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    n = CGlobals::Size_Total_Matrix;
    if numprocs1 <= n {
        'port_c_scope_21036: {
            av_num = n as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_21105: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_21127: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs1 - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_21037: {
            'port_c_scope_21038: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_21073: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_21039: {
                ID = n;
                while ID < numprocs1 {
                    'port_c_scope_21043: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if SCF_iter == 1 as ::core::ffi::c_int
        || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
    {
        'port_c_scope_21011: {
            Overlap_Cluster(CntOLP, CGlobals::S, MP);
        }
    }
    'port_c_scope_16890: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_20983: {
                Hamiltonian_Cluster(*nh.offset(spin as isize), *H.offset(spin as isize), MP);
            }
            spin += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int
        || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
    {
        'port_c_scope_20558: {
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }

            bcast_flag = 1 as ::core::ffi::c_int;
            if numprocs0 < n && (1 as ::core::ffi::c_int) < numprocs0 {
                Eigen_PReHH(
                    CGlobals::mpi_comm_level1,
                    CGlobals::S,
                    *ko.offset(0 as ::core::ffi::c_int as isize),
                    n,
                    n,
                    bcast_flag,
                );
            } else {
                Eigen_lapack(
                    CGlobals::S,
                    *ko.offset(0 as ::core::ffi::c_int as isize),
                    n,
                    n,
                );
            }
            'port_c_scope_20562: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_20870: {
                        if *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize)
                            < 0.0f64
                        {
                            *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) =
                                1.0e-14f64;
                        }
                        *CGlobals::EV_S.offset(l as isize) =
                            *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize);
                    }
                    l += 1;
                }
            }
            'port_c_scope_20563: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_20837: {
                        *CGlobals::IEV_S.offset(l as isize) = 1.0f64
                            / sqrt(
                                *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize),
                            );
                    }
                    l += 1;
                }
            }
            CGlobals::SP_PEV = 1 as ::core::ffi::c_int;
            'port_c_scope_20565: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= n - 3 as ::core::ffi::c_int {
                    'port_c_scope_20653: {
                        crate::port_openmp::parallel(&|| {
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            'port_c_scope_20654: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_20658: {
                                    j1 = 1 as ::core::ffi::c_int + OMPID;
                                    while j1 <= n {
                                        'port_c_scope_20662: {
                                            *(*CGlobals::S
                                                .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 2 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 2 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 3 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 3 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                        }
                                        j1 += Nthrds;
                                    }
                                }
                            }
                        });
                    }
                    i1 += 4 as ::core::ffi::c_int;
                }
            }
            i1s = n - n % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            'port_c_scope_20567: {
                i1 = i1s;
                while i1 <= n {
                    'port_c_scope_20588: {
                        'port_c_scope_20589: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= n {
                                'port_c_scope_20593: {
                                    *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) =
                                        *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize)
                                            * *CGlobals::IEV_S.offset(j1 as isize);
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_20570: {
                    dtime(&raw mut etime);
                    time1 += etime - stime;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_16893: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_20518: {
                'port_c_scope_20519: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_20523: {
                            *(*ko.offset(spin as isize)).offset(i1 as isize) = 10000.0f64;
                        }
                        i1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    spin = myworld1;
    loop {
        if measure_time != 0 as ::core::ffi::c_int {
            dtime(&raw mut stime);
        }
        'port_c_scope_16896: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_20434: {
                    'port_c_scope_20435: {
                        j1 = i1 + 1 as ::core::ffi::c_int;
                        while j1 <= n {
                            'port_c_scope_20439: {
                                tmp1 = *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize);
                                tmp2 = *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize);
                                *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) = tmp2;
                                *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize) = tmp1;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_16897: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n - 3 as ::core::ffi::c_int {
                'port_c_scope_20147: {
                    crate::port_openmp::parallel(&|| {
                        let mut OMPID: ::core::ffi::c_int = 0;
                        let mut Nthrds: ::core::ffi::c_int = 0;
                        let mut Nprocs: ::core::ffi::c_int = 0;
                        let mut j1: ::core::ffi::c_int = 0;
                        let mut sum0: ::core::ffi::c_double = 0.;
                        let mut sum1: ::core::ffi::c_double = 0.;
                        let mut sum2: ::core::ffi::c_double = 0.;
                        let mut sum3: ::core::ffi::c_double = 0.;
                        let mut l: ::core::ffi::c_int = 0;
                        'port_c_scope_20148: {
                            OMPID = omp_get_thread_num();
                            Nthrds = omp_get_num_threads();
                            Nprocs = omp_get_num_procs();
                            'port_c_scope_20152: {
                                j1 = *is1.offset(myid1 as isize) + OMPID;
                                while j1 <= *ie1.offset(myid1 as isize) {
                                    'port_c_scope_20156: {
                                        sum0 = 0.0f64;
                                        sum1 = 0.0f64;
                                        sum2 = 0.0f64;
                                        sum3 = 0.0f64;
                                        'port_c_scope_20161: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= n {
                                                'port_c_scope_20241: {
                                                    sum0 += *(*(*H.offset(spin as isize)).offset(
                                                        (i1 + 0 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*CGlobals::S.offset(j1 as isize))
                                                            .offset(l as isize);
                                                    sum1 += *(*(*H.offset(spin as isize)).offset(
                                                        (i1 + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*CGlobals::S.offset(j1 as isize))
                                                            .offset(l as isize);
                                                    sum2 += *(*(*H.offset(spin as isize)).offset(
                                                        (i1 + 2 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*CGlobals::S.offset(j1 as isize))
                                                            .offset(l as isize);
                                                    sum3 += *(*(*H.offset(spin as isize)).offset(
                                                        (i1 + 3 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*CGlobals::S.offset(j1 as isize))
                                                            .offset(l as isize);
                                                }
                                                l += 1;
                                            }
                                        }
                                        *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 0 as ::core::ffi::c_int) as isize) = sum0;
                                        *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize) = sum1;
                                        *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 2 as ::core::ffi::c_int) as isize) = sum2;
                                        *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 3 as ::core::ffi::c_int) as isize) = sum3;
                                    }
                                    j1 += Nthrds;
                                }
                            }
                        }
                    });
                }
                i1 += 4 as ::core::ffi::c_int;
            }
        }
        i1s = n - n % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        'port_c_scope_16899: {
            i1s = i1s;
            while i1 <= n {
                'port_c_scope_20039: {
                    'port_c_scope_20040: {
                        j1 = *is1.offset(myid1 as isize);
                        while j1 <= *ie1.offset(myid1 as isize) {
                            'port_c_scope_20044: {
                                sum = 0.0f64;
                                'port_c_scope_20046: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= n {
                                        'port_c_scope_20067: {
                                            sum += *(*(*H.offset(spin as isize))
                                                .offset(i1 as isize))
                                            .offset(l as isize)
                                                * *(*CGlobals::S.offset(j1 as isize))
                                                    .offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                                *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                    .offset(i1 as isize) = sum;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_16900: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n - 3 as ::core::ffi::c_int {
                'port_c_scope_19752: {
                    crate::port_openmp::parallel(&|| {
                        let mut OMPID: ::core::ffi::c_int = 0;
                        let mut Nthrds: ::core::ffi::c_int = 0;
                        let mut Nprocs: ::core::ffi::c_int = 0;
                        let mut j1: ::core::ffi::c_int = 0;
                        let mut sum0: ::core::ffi::c_double = 0.;
                        let mut sum1: ::core::ffi::c_double = 0.;
                        let mut sum2: ::core::ffi::c_double = 0.;
                        let mut sum3: ::core::ffi::c_double = 0.;
                        let mut l: ::core::ffi::c_int = 0;
                        'port_c_scope_19753: {
                            OMPID = omp_get_thread_num();
                            Nthrds = omp_get_num_threads();
                            Nprocs = omp_get_num_procs();
                            'port_c_scope_19757: {
                                j1 = *is1.offset(myid1 as isize) + OMPID;
                                while j1 <= *ie1.offset(myid1 as isize) {
                                    'port_c_scope_19761: {
                                        sum0 = 0.0f64;
                                        sum1 = 0.0f64;
                                        sum2 = 0.0f64;
                                        sum3 = 0.0f64;
                                        'port_c_scope_19766: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= n {
                                                'port_c_scope_19846: {
                                                    sum0 += *(*CGlobals::S.offset(
                                                        (i1 + 0 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*C.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum1 += *(*CGlobals::S.offset(
                                                        (i1 + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*C.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum2 += *(*CGlobals::S.offset(
                                                        (i1 + 2 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*C.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum3 += *(*CGlobals::S.offset(
                                                        (i1 + 3 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*C.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                }
                                                l += 1;
                                            }
                                        }
                                        *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 0 as ::core::ffi::c_int) as isize) = sum0;
                                        *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize) = sum1;
                                        *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 2 as ::core::ffi::c_int) as isize) = sum2;
                                        *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                            .offset((i1 + 3 as ::core::ffi::c_int) as isize) = sum3;
                                    }
                                    j1 += Nthrds;
                                }
                            }
                        }
                    });
                }
                i1 += 4 as ::core::ffi::c_int;
            }
        }
        i1s = n - n % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        'port_c_scope_16902: {
            i1 = i1s;
            while i1 <= n {
                'port_c_scope_19644: {
                    'port_c_scope_19645: {
                        j1 = *is1.offset(myid1 as isize);
                        while j1 <= *ie1.offset(myid1 as isize) {
                            'port_c_scope_19649: {
                                sum = 0.0f64;
                                'port_c_scope_19651: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= n {
                                        'port_c_scope_19672: {
                                            sum += *(*CGlobals::S.offset(i1 as isize))
                                                .offset(l as isize)
                                                * *(*(*C.offset(spin as isize))
                                                    .offset(j1 as isize))
                                                .offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                                *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                    .offset(i1 as isize) = sum;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        BroadCast_ReMatrix(
            *MPI_CommWD1.offset(myworld1 as isize),
            *H.offset(spin as isize),
            n,
            is1,
            ie1,
            myid1,
            numprocs1,
            stat_send,
            request_send,
            request_recv,
        );
        'port_c_scope_16904: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_19559: {
                    'port_c_scope_19560: {
                        j1 = 1 as ::core::ffi::c_int;
                        while j1 <= n {
                            'port_c_scope_19564: {
                                *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                    .offset(i1 as isize) = *(*(*H.offset(spin as isize))
                                    .offset(i1 as isize))
                                .offset(j1 as isize);
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        EV_cut0 = Threshold_OLP_Eigen;
        'port_c_scope_16906: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_19421: {
                    if *CGlobals::EV_S.offset(i1 as isize) < EV_cut0 {
                        'port_c_scope_19503: {
                            *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                .offset(i1 as isize) +=
                                pow(*CGlobals::EV_S.offset(i1 as isize) / EV_cut0, -2.0f64)
                                    - 1.0f64;
                        }
                    }
                    if 1.0e+3f64
                        < *(*(*C.offset(spin as isize)).offset(i1 as isize)).offset(i1 as isize)
                    {
                        'port_c_scope_19425: {
                            'port_c_scope_19426: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_19446: {
                                        *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                            .offset(j1 as isize) = 0.0f64;
                                        *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                    }
                                    j1 += 1;
                                }
                            }
                            *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                .offset(i1 as isize) = 1.0e+4f64;
                        }
                    }
                }
                i1 += 1;
            }
        }
        if SCF_iter == 1 as ::core::ffi::c_int
            || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
        {
            'port_c_scope_19318: {
                MaxN = n;
            }
        } else {
            'port_c_scope_19319: {
                if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                    == 0 as ::core::ffi::c_int
                {
                    lumos = n as ::core::ffi::c_double * 0.100f64;
                } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
                    == 0 as ::core::ffi::c_int
                {
                    lumos = n as ::core::ffi::c_double * 0.200f64;
                }
                if lumos < 400.0f64 {
                    lumos = 400.0f64;
                }
                MaxN = ((TZ - CGlobals::system_charge)
                    / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                    + lumos as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
                if n < MaxN {
                    MaxN = n;
                }
                if CGlobals::cal_partial_charge != 0 {
                    MaxN = n;
                }
            }
        }
        if numprocs1 <= MaxN {
            'port_c_scope_19167: {
                av_num = MaxN as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
                'port_c_scope_19237: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs1 {
                        'port_c_scope_19259: {
                            *is2.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                                as ::core::ffi::c_int
                                + 1 as ::core::ffi::c_int;
                            *ie2.offset(ID as isize) = (av_num
                                * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                                as ::core::ffi::c_int;
                        }
                        ID += 1;
                    }
                }
                *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                *ie2.offset((numprocs1 - 1 as ::core::ffi::c_int) as isize) = MaxN;
            }
        } else {
            'port_c_scope_19168: {
                'port_c_scope_19169: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < MaxN {
                        'port_c_scope_19205: {
                            *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                            *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        }
                        ID += 1;
                    }
                }
                'port_c_scope_19170: {
                    ID = MaxN;
                    while ID < numprocs1 {
                        'port_c_scope_19174: {
                            *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                            *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                        }
                        ID += 1;
                    }
                }
            }
        }

        if measure_time != 0 as ::core::ffi::c_int {
            'port_c_scope_19151: {
                dtime(&raw mut etime);
                time2 += etime - stime;
            }
        }
        if measure_time != 0 as ::core::ffi::c_int {
            dtime(&raw mut stime);
        }
        bcast_flag = 0 as ::core::ffi::c_int;
        if numprocs1 < n && (1 as ::core::ffi::c_int) < numprocs1 {
            Eigen_PReHH(
                *MPI_CommWD1.offset(myworld1 as isize),
                *C.offset(spin as isize),
                *ko.offset(spin as isize),
                n,
                MaxN,
                bcast_flag,
            );
        } else {
            Eigen_lapack(*C.offset(spin as isize), *ko.offset(spin as isize), n, n);
        }
        'port_c_scope_16913: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_19021: {
                    'port_c_scope_19022: {
                        j1 = *is2.offset(myid1 as isize);
                        while j1 <= *ie2.offset(myid1 as isize) {
                            'port_c_scope_19026: {
                                *(*(*H.offset(spin as isize)).offset(j1 as isize))
                                    .offset(i1 as isize) = *(*(*C.offset(spin as isize))
                                    .offset(i1 as isize))
                                .offset(j1 as isize);
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        if measure_time != 0 as ::core::ffi::c_int {
            'port_c_scope_19003: {
                dtime(&raw mut etime);
                time3 += etime - stime;
            }
        }
        if measure_time != 0 as ::core::ffi::c_int {
            dtime(&raw mut stime);
        }

        'port_c_scope_16916: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_18916: {
                    'port_c_scope_18917: {
                        j1 = i1 + 1 as ::core::ffi::c_int;
                        while j1 <= n {
                            'port_c_scope_18921: {
                                tmp1 = *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize);
                                tmp2 = *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize);
                                *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) = tmp2;
                                *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize) = tmp1;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_16917: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= n - 3 as ::core::ffi::c_int {
                'port_c_scope_18627: {
                    crate::port_openmp::parallel(&|| {
                        let mut OMPID: ::core::ffi::c_int = 0;
                        let mut Nthrds: ::core::ffi::c_int = 0;
                        let mut Nprocs: ::core::ffi::c_int = 0;
                        let mut j1: ::core::ffi::c_int = 0;
                        let mut sum0: ::core::ffi::c_double = 0.;
                        let mut sum1: ::core::ffi::c_double = 0.;
                        let mut sum2: ::core::ffi::c_double = 0.;
                        let mut sum3: ::core::ffi::c_double = 0.;
                        let mut l: ::core::ffi::c_int = 0;
                        'port_c_scope_18628: {
                            OMPID = omp_get_thread_num();
                            Nthrds = omp_get_num_threads();
                            Nprocs = omp_get_num_procs();
                            'port_c_scope_18632: {
                                j1 = *is2.offset(myid1 as isize);
                                while j1 <= *ie2.offset(myid1 as isize) {
                                    'port_c_scope_18636: {
                                        sum0 = 0.0f64;
                                        sum1 = 0.0f64;
                                        sum2 = 0.0f64;
                                        sum3 = 0.0f64;
                                        'port_c_scope_18641: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= n {
                                                'port_c_scope_18725: {
                                                    sum0 += *(*CGlobals::S.offset(
                                                        (i1 + 0 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*H.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum1 += *(*CGlobals::S.offset(
                                                        (i1 + 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*H.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum2 += *(*CGlobals::S.offset(
                                                        (i1 + 2 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*H.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                    sum3 += *(*CGlobals::S.offset(
                                                        (i1 + 3 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(l as isize)
                                                        * *(*(*H.offset(spin as isize))
                                                            .offset(j1 as isize))
                                                        .offset(l as isize);
                                                }
                                                l += 1;
                                            }
                                        }
                                        // Original C689-C692: every worker repeats these same stores.
                                        // Keep that work distribution and synchronize only the four stores.
                                        crate::port_openmp::port_critical(|| {
                                            *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                .offset((i1 + 0 as ::core::ffi::c_int) as isize) =
                                                sum0;
                                            *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize) =
                                                sum1;
                                            *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                .offset((i1 + 2 as ::core::ffi::c_int) as isize) =
                                                sum2;
                                            *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                .offset((i1 + 3 as ::core::ffi::c_int) as isize) =
                                                sum3;
                                        });
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                    });
                }
                i1 += 4 as ::core::ffi::c_int;
            }
        }
        i1s = n - n % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        'port_c_scope_16919: {
            i1 = i1s;
            while i1 <= n {
                'port_c_scope_18517: {
                    'port_c_scope_18518: {
                        j1 = *is2.offset(myid1 as isize);
                        while j1 <= *ie2.offset(myid1 as isize) {
                            'port_c_scope_18522: {
                                sum = 0.0f64;
                                'port_c_scope_18524: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= n {
                                        'port_c_scope_18546: {
                                            sum += *(*CGlobals::S.offset(i1 as isize))
                                                .offset(l as isize)
                                                * *(*(*H.offset(spin as isize))
                                                    .offset(j1 as isize))
                                                .offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                                *(*(*C.offset(spin as isize)).offset(j1 as isize))
                                    .offset(i1 as isize) = sum;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        BroadCast_ReMatrix(
            *MPI_CommWD1.offset(myworld1 as isize),
            *C.offset(spin as isize),
            n,
            is2,
            ie2,
            myid1,
            numprocs1,
            stat_send,
            request_send,
            request_recv,
        );
        if measure_time != 0 as ::core::ffi::c_int {
            'port_c_scope_18465: {
                dtime(&raw mut etime);
                time4 += etime - stime;
            }
        }

        if !(SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }

    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }
    nstep = 8 as ::core::ffi::c_int * MaxN * n
        / (1000000 as ::core::ffi::c_int * 100 as ::core::ffi::c_int)
        + 1 as ::core::ffi::c_int;
    wstep = MaxN / nstep;
    res = (MaxN as ::core::ffi::c_double / nstep as ::core::ffi::c_double
        - wstep as ::core::ffi::c_double)
        * nstep as ::core::ffi::c_double
        + 3.0f64;
    ires = res as ::core::ffi::c_int;
    OneD_Mat1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((wstep + ires) as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_16929: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_18095: {
                'port_c_scope_18096: {
                    step = 0 as ::core::ffi::c_int;
                    while step < nstep {
                        'port_c_scope_18100: {
                            istart = step * wstep + 1 as ::core::ffi::c_int;
                            iend = (step + 1 as ::core::ffi::c_int) * wstep;
                            if MaxN < iend {
                                iend = MaxN;
                            }
                            if step == nstep - 1 as ::core::ffi::c_int {
                                iend = MaxN;
                            }
                            if istart <= iend {
                                'port_c_scope_18107: {
                                    'port_c_scope_18108: {
                                        i = istart;
                                        while i <= iend {
                                            'port_c_scope_18227: {
                                                i1 = (i - istart) * n;
                                                'port_c_scope_18229: {
                                                    j = 1 as ::core::ffi::c_int;
                                                    while j <= n {
                                                        'port_c_scope_18233: {
                                                            k = i1 + j - 1 as ::core::ffi::c_int;
                                                            *OneD_Mat1.offset(k as isize) =
                                                                *(*(*C.offset(spin as isize))
                                                                    .offset(i as isize))
                                                                .offset(j as isize);
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    MPI_Barrier(CGlobals::mpi_comm_level1);
                                    MPI_Bcast(
                                        OneD_Mat1.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        (iend - istart + 1 as ::core::ffi::c_int) * n,
                                        MPI_DOUBLE,
                                        *Comm_World_StartID1.offset(spin as isize),
                                        CGlobals::mpi_comm_level1,
                                    );
                                    'port_c_scope_18111: {
                                        i = istart;
                                        while i <= iend {
                                            'port_c_scope_18115: {
                                                i1 = (i - istart) * n;
                                                'port_c_scope_18117: {
                                                    j = 1 as ::core::ffi::c_int;
                                                    while j <= n {
                                                        'port_c_scope_18121: {
                                                            k = i1 + j - 1 as ::core::ffi::c_int;
                                                            *(*(*C.offset(spin as isize))
                                                                .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *OneD_Mat1.offset(k as isize);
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
                        }
                        step += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_16930: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_18050: {
                MPI_Bcast(
                    (*ko.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    MaxN,
                    MPI_DOUBLE,
                    *Comm_World_StartID1.offset(spin as isize),
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    free(OneD_Mat1 as *mut ::core::ffi::c_void);
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_17238: {
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 30.0f64;
            ChemP_MIN = -30.0f64;
            loop {
                'port_c_scope_17835: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    Num_State = 0.0f64;
                    'port_c_scope_17849: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_17900: {
                                'port_c_scope_17901: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= MaxN {
                                        'port_c_scope_17905: {
                                            x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            Num_State = Num_State + spin_degeneracy * FermiF;
                                            if 0.5f64 < FermiF {
                                                CGlobals::Cluster_HOMO[spin as usize] = i1;
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-14f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_17820: {
                    dtime(&raw mut etime);
                    time5 += etime - stime;
                }
            }
            let mut range_Ha: ::core::ffi::c_double =
                (CGlobals::CDDF_max_eV - CGlobals::CDDF_min_eV) / eV2Hartree;
            let mut p1: ::core::ffi::c_double = CGlobals::CDDF_AddMaxE / eV2Hartree;
            let mut k2: ::core::ffi::c_double = 0.;
            let mut k3: ::core::ffi::c_double = 0.;
            let mut FDFi: ::core::ffi::c_double = 0.;
            let mut FDFl: ::core::ffi::c_double = 0.;
            let mut x_cut: ::core::ffi::c_double = 30.0f64;
            let mut ChemP_ori: ::core::ffi::c_double = CGlobals::ChemP;
            CGlobals::ChemP = ChemP_ori + CGlobals::CDDF_Shift_ChemP;
            if myid0 == Host_ID {
                'port_c_scope_17779: {
                    printf(
                        b" Chemical Potential + Shifted Chemical Potential = %8.5lf + %8.5lf = %8.5lf (eV)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        ChemP_ori * eV2Hartree,
                        CGlobals::CDDF_Shift_ChemP * eV2Hartree,
                        CGlobals::ChemP * eV2Hartree,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_17253: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_17528: {
                        'port_c_scope_17529: {
                            i = 0 as ::core::ffi::c_int;
                            while i < MaxN {
                                'port_c_scope_17533: {
                                    eig = *(*ko.offset(spin as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize);
                                    x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                                    if x < -x_cut {
                                        FDFi = 1.0f64;
                                    } else if x > x_cut {
                                        FDFi = 0.0f64;
                                    } else {
                                        FDFi = 1.0f64 / (1.0f64 + exp(x));
                                    }
                                    'port_c_scope_17537: {
                                        l = i + 1 as ::core::ffi::c_int;
                                        while l < MaxN {
                                            'port_c_scope_17541: {
                                                eig = *(*ko.offset(spin as isize))
                                                    .offset((l + 1 as ::core::ffi::c_int) as isize);
                                                x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                                                if x < -x_cut {
                                                    FDFl = 1.0f64;
                                                } else if x > x_cut {
                                                    FDFl = 0.0f64;
                                                } else {
                                                    FDFl = 1.0f64 / (1.0f64 + exp(x));
                                                }
                                                k2 = FDFi - FDFl;
                                                k3 = fabs(
                                                    *(*ko.offset(spin as isize)).offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ) - *(*ko.offset(spin as isize)).offset(
                                                        (l + 1 as ::core::ffi::c_int) as isize,
                                                    ),
                                                );
                                                if k2
                                                    != 0 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double
                                                    && k3 <= range_Ha + p1
                                                    && l > j
                                                {
                                                    j = l;
                                                }
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if j > CGlobals::CDDF_max_unoccupied_state {
                'port_c_scope_17509: {
                    CGlobals::CDDF_max_unoccupied_state = j;
                }
            } else {
                'port_c_scope_17510: {
                    j = CGlobals::CDDF_max_unoccupied_state;
                }
            }
            MPI_Allreduce(
                &raw mut j as *const ::core::ffi::c_void,
                &raw mut CGlobals::CDDF_max_unoccupied_state as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_INT,
                MPI_MAX,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_17256: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_17279: {
                        'port_c_scope_17280: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= MaxN {
                                'port_c_scope_17367: {
                                    x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                    if SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_17374: {
                                            *fd_dist
                                                .offset((i1 - 1 as ::core::ffi::c_int) as isize) =
                                                2.0f64 * FermiF;
                                        }
                                    } else if SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_17377: {
                                            *fd_dist
                                                .offset((i1 - 1 as ::core::ffi::c_int) as isize) =
                                                FermiF;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_17281: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 < n2 - 1 as ::core::ffi::c_int {
                                'port_c_scope_17310: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 < n2 - 1 as ::core::ffi::c_int {
                                        *(*LCAO.offset(j1 as isize)).offset(i1 as isize) = Complex(
                                            *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                                .offset(j1 as isize),
                                            0.0f64,
                                        );
                                        j1 += 1;
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        Calc_band_optical_col_1(
                            0.0f64,
                            0.0f64,
                            0.0f64,
                            spin,
                            n,
                            *ko.offset(spin as isize),
                            LCAO,
                            fd_dist,
                            CGlobals::ChemP,
                        );
                    }
                    spin += 1;
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_17259: {
                    dtime(&raw mut etime);
                    time6 += etime - stime;
                }
            }
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_17200: {
            printf(b"Cluster_DFT myid=%2d time1=%7.3f time2=%7.3f time3=%7.3f time4=%7.3f time5=%7.3f time6=%7.3f time7=%7.3f\n\0" as *const u8 as *const ::core::ffi::c_char, myid0,time1,time2,time3,time4,time5,time6,time7);
            fflush(CGlobals::stdout);
        }
    }
    Calc_optical_col_2(n, 1.0f64);
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_16943: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_17083: {
                'port_c_scope_17084: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n2 {
                        'port_c_scope_17100: {
                            free(*(*H.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_16945: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < n2 {
            free(*LCAO.offset(i1 as isize) as *mut ::core::ffi::c_void);
            i1 += 1;
        }
    }
    free(LCAO as *mut ::core::ffi::c_void);
    free(fd_dist as *mut ::core::ffi::c_void);
    if Num_Comm_World1 <= numprocs0 {
        'port_c_scope_17016: {
            MPI_Comm_free(MPI_CommWD1.offset(myworld1 as isize) as *mut MPI_Comm);
        }
    }
    free(NPROCS_ID1 as *mut ::core::ffi::c_void);
    free(Comm_World1 as *mut ::core::ffi::c_void);
    free(NPROCS_WD1 as *mut ::core::ffi::c_void);
    free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
    free(MPI_CommWD1 as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Cluster_non_collinear_Optical(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut ki: ::core::ffi::c_int = 0;
    let mut kj: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut HOMO0: ::core::ffi::c_int = 0;
    let mut HOMO1: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut spin: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eig: ::core::ffi::c_double = 0.;
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut sum_i: ::core::ffi::c_double = 0.;
    let mut sum_r: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut sum_r0: ::core::ffi::c_double = 0.;
    let mut sum_i0: ::core::ffi::c_double = 0.;
    let mut sum_r1: ::core::ffi::c_double = 0.;
    let mut sum_i1: ::core::ffi::c_double = 0.;
    let mut sum_r00: ::core::ffi::c_double = 0.;
    let mut sum_i00: ::core::ffi::c_double = 0.;
    let mut sum_r01: ::core::ffi::c_double = 0.;
    let mut sum_i01: ::core::ffi::c_double = 0.;
    let mut sum_r10: ::core::ffi::c_double = 0.;
    let mut sum_i10: ::core::ffi::c_double = 0.;
    let mut sum_r11: ::core::ffi::c_double = 0.;
    let mut sum_i11: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut my_sum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize] = [[::core::ptr::null_mut::<::core::ffi::c_char>();
        (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = ::core::mem::transmute::<
        [u8; YOUSO10 as usize],
        [::core::ffi::c_char; YOUSO10 as usize],
    >(
        *b".EV\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut fd_dist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LCAO: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_12523: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16581: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12528: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16509: {
                let fresh0 = &raw mut *H.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12530: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16470: {
                let fresh1 = &raw mut *C.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Calc_NabraMatrixElements();
    Set_MPIworld_for_optical(myid, numprocs);
    Initialize_optical();
    fd_dist = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LCAO = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12542: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < n2 {
            let fresh2 = &raw mut *LCAO.offset(i1 as isize);
            *fresh2 =
                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
                    as *mut dcomplex;
            i1 += 1;
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_16299: {
            time1 = 0.0;
            time2 = 0.0;
            time3 = 0.0;
            time4 = 0.0;
            time5 = 0.0;
            time6 = 0.0;
            time7 = 0.0;
        }
    }

    TZ = 0.0f64;
    'port_c_scope_12546: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16264: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    n = CGlobals::Size_Total_Matrix;
    if numprocs <= n {
        'port_c_scope_16109: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_16178: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_16200: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_16110: {
            'port_c_scope_16111: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_16146: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_16112: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_16116: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_12549: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_16067: {
                *is12.offset(ID as isize) =
                    2 as ::core::ffi::c_int * *is1.offset(ID as isize) - 1 as ::core::ffi::c_int;
                *ie12.offset(ID as isize) = 2 as ::core::ffi::c_int * *ie1.offset(ID as isize);
            }
            ID += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int
        || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
    {
        'port_c_scope_15651: {
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }

            Overlap_Cluster(CntOLP, CGlobals::S, MP);
            bcast_flag = 1 as ::core::ffi::c_int;
            if numprocs < n {
                Eigen_PReHH(CGlobals::mpi_comm_level1, CGlobals::S, ko, n, n, bcast_flag);
            } else {
                Eigen_lapack(CGlobals::S, ko, n, n);
            }
            'port_c_scope_15656: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_15962: {
                        if *ko.offset(l as isize) < 0.0f64 {
                            *ko.offset(l as isize) = 1.0e-14f64;
                        }
                        *CGlobals::EV_S.offset(l as isize) = *ko.offset(l as isize);
                    }
                    l += 1;
                }
            }
            'port_c_scope_15657: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_15932: {
                        *CGlobals::IEV_S.offset(l as isize) = 1.0f64 / sqrt(*ko.offset(l as isize));
                    }
                    l += 1;
                }
            }
            CGlobals::SP_PEV = 1 as ::core::ffi::c_int;
            'port_c_scope_15659: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= n - 3 as ::core::ffi::c_int {
                    'port_c_scope_15748: {
                        crate::port_openmp::parallel(&|| {
                            let mut OMPID: ::core::ffi::c_int = 0;
                            let mut Nthrds: ::core::ffi::c_int = 0;
                            let mut Nprocs: ::core::ffi::c_int = 0;
                            let mut j1: ::core::ffi::c_int = 0;
                            'port_c_scope_15749: {
                                OMPID = omp_get_thread_num();
                                Nthrds = omp_get_num_threads();
                                Nprocs = omp_get_num_procs();
                                'port_c_scope_15753: {
                                    j1 = 1 as ::core::ffi::c_int + OMPID;
                                    while j1 <= n {
                                        'port_c_scope_15757: {
                                            *(*CGlobals::S
                                                .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 2 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 2 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                            *(*CGlobals::S
                                                .offset((i1 + 3 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize) = *(*CGlobals::S
                                                .offset((i1 + 3 as ::core::ffi::c_int) as isize))
                                            .offset(j1 as isize)
                                                * *CGlobals::IEV_S.offset(j1 as isize);
                                        }
                                        j1 += Nthrds;
                                    }
                                }
                            }
                        });
                    }
                    i1 += 4 as ::core::ffi::c_int;
                }
            }
            i1s = n - n % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            'port_c_scope_15661: {
                i1 = i1s;
                while i1 <= n {
                    'port_c_scope_15682: {
                        'port_c_scope_15683: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= n {
                                'port_c_scope_15687: {
                                    *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) =
                                        *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize)
                                            * *CGlobals::IEV_S.offset(j1 as isize);
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_15664: {
                    dtime(&raw mut etime);
                    time1 += etime - stime;
                }
            }
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }
    Hamiltonian_Cluster_NC(nh, ImNL, H, MP);
    'port_c_scope_12553: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_15612: {
                *ko.offset(i1 as isize) = 10000.0f64;
            }
            i1 += 1;
        }
    }
    'port_c_scope_12554: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= n {
            'port_c_scope_15532: {
                'port_c_scope_15533: {
                    j1 = i1 + 1 as ::core::ffi::c_int;
                    while j1 <= n {
                        'port_c_scope_15537: {
                            tmp1 = *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize);
                            tmp2 = *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize);
                            *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) = tmp2;
                            *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize) = tmp1;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_12555: {
        j1 = *is1.offset(myid as isize);
        while j1 <= *ie1.offset(myid as isize) {
            'port_c_scope_15269: {
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut sum_r0: ::core::ffi::c_double = 0.;
                    let mut sum_i0: ::core::ffi::c_double = 0.;
                    let mut sum_r1: ::core::ffi::c_double = 0.;
                    let mut sum_i1: ::core::ffi::c_double = 0.;
                    let mut l: ::core::ffi::c_int = 0;
                    'port_c_scope_15270: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_15274: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_15278: {
                                    sum_r0 = 0.0f64;
                                    sum_i0 = 0.0f64;
                                    sum_r1 = 0.0f64;
                                    sum_i1 = 0.0f64;
                                    'port_c_scope_15283: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_15355: {
                                                sum_r0 += (*(*H.offset(i1 as isize))
                                                    .offset(l as isize))
                                                .r * *(*CGlobals::S.offset(j1 as isize))
                                                    .offset(l as isize);
                                                sum_i0 += (*(*H.offset(i1 as isize))
                                                    .offset(l as isize))
                                                .i * *(*CGlobals::S.offset(j1 as isize))
                                                    .offset(l as isize);
                                                sum_r1 += (*(*H.offset(i1 as isize))
                                                    .offset((n + l) as isize))
                                                .r * *(*CGlobals::S.offset(j1 as isize))
                                                    .offset(l as isize);
                                                sum_i1 += (*(*H.offset(i1 as isize))
                                                    .offset((n + l) as isize))
                                                .i * *(*CGlobals::S.offset(j1 as isize))
                                                    .offset(l as isize);
                                            }
                                            l += 1;
                                        }
                                    }
                                    (*(*C.offset(
                                        (2 as ::core::ffi::c_int * j1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i1 as isize))
                                    .r = sum_r0;
                                    (*(*C.offset(
                                        (2 as ::core::ffi::c_int * j1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(i1 as isize))
                                    .i = sum_i0;
                                    (*(*C.offset((2 as ::core::ffi::c_int * j1) as isize))
                                        .offset(i1 as isize))
                                    .r = sum_r1;
                                    (*(*C.offset((2 as ::core::ffi::c_int * j1) as isize))
                                        .offset(i1 as isize))
                                    .i = sum_i1;
                                }
                                i1 += Nthrds;
                            }
                        }
                    }
                });
            }
            j1 += 1;
        }
    }
    'port_c_scope_12556: {
        j1 = *is1.offset(myid as isize);
        while j1 <= *ie1.offset(myid as isize) {
            'port_c_scope_14792: {
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut sum_r00: ::core::ffi::c_double = 0.;
                    let mut sum_i00: ::core::ffi::c_double = 0.;
                    let mut sum_r01: ::core::ffi::c_double = 0.;
                    let mut sum_i01: ::core::ffi::c_double = 0.;
                    let mut sum_r10: ::core::ffi::c_double = 0.;
                    let mut sum_i10: ::core::ffi::c_double = 0.;
                    let mut sum_r11: ::core::ffi::c_double = 0.;
                    let mut sum_i11: ::core::ffi::c_double = 0.;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut jj1: ::core::ffi::c_int = 0;
                    let mut jj2: ::core::ffi::c_int = 0;
                    'port_c_scope_14793: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_14797: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= n {
                                'port_c_scope_14801: {
                                    sum_r00 = 0.0f64;
                                    sum_i00 = 0.0f64;
                                    sum_r01 = 0.0f64;
                                    sum_i01 = 0.0f64;
                                    sum_r10 = 0.0f64;
                                    sum_i10 = 0.0f64;
                                    sum_r11 = 0.0f64;
                                    sum_i11 = 0.0f64;
                                    jj1 = 2 as ::core::ffi::c_int * j1 - 1 as ::core::ffi::c_int;
                                    jj2 = 2 as ::core::ffi::c_int * j1;
                                    'port_c_scope_14812: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_14962: {
                                                sum_r00 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj1 as isize))
                                                        .offset(l as isize))
                                                    .r;
                                                sum_i00 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj1 as isize))
                                                        .offset(l as isize))
                                                    .i;
                                                sum_r01 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj1 as isize))
                                                        .offset((l + n) as isize))
                                                    .r;
                                                sum_i01 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj1 as isize))
                                                        .offset((l + n) as isize))
                                                    .i;
                                                sum_r10 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj2 as isize))
                                                        .offset(l as isize))
                                                    .r;
                                                sum_i10 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj2 as isize))
                                                        .offset(l as isize))
                                                    .i;
                                                sum_r11 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj2 as isize))
                                                        .offset((l + n) as isize))
                                                    .r;
                                                sum_i11 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*C.offset(jj2 as isize))
                                                        .offset((l + n) as isize))
                                                    .i;
                                            }
                                            l += 1;
                                        }
                                    }
                                    (*(*H.offset(jj1 as isize)).offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = sum_r00;
                                    (*(*H.offset(jj1 as isize)).offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = sum_i00;
                                    (*(*H.offset(jj1 as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .r = sum_r01;
                                    (*(*H.offset(jj1 as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .i = sum_i01;
                                    (*(*H.offset(jj2 as isize)).offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = sum_r10;
                                    (*(*H.offset(jj2 as isize)).offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = sum_i10;
                                    (*(*H.offset(jj2 as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .r = sum_r11;
                                    (*(*H.offset(jj2 as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .i = sum_i11;
                                }
                                i1 += Nthrds;
                            }
                        }
                    }
                });
            }
            j1 += 1;
        }
    }
    BroadCast_ComplexMatrix(
        CGlobals::mpi_comm_level1,
        H,
        2 as ::core::ffi::c_int * n,
        is12,
        ie12,
        myid,
        numprocs,
        stat_send,
        request_send,
        request_recv,
    );
    'port_c_scope_12558: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_14692: {
                'port_c_scope_14693: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_14697: {
                            (*(*C.offset(j1 as isize)).offset(i1 as isize)).r =
                                (*(*H.offset(i1 as isize)).offset(j1 as isize)).r;
                            (*(*C.offset(j1 as isize)).offset(i1 as isize)).i =
                                (*(*H.offset(i1 as isize)).offset(j1 as isize)).i;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    EV_cut0 = Threshold_OLP_Eigen;
    'port_c_scope_12560: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= n {
            'port_c_scope_14435: {
                if *CGlobals::EV_S.offset(i1 as isize) < EV_cut0 {
                    'port_c_scope_14596: {
                        (*(*C.offset(
                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(
                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize,
                        ))
                        .r += pow(*CGlobals::EV_S.offset(i1 as isize) / EV_cut0, -2.0f64) - 1.0f64;
                        (*(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                            .offset((2 as ::core::ffi::c_int * i1) as isize))
                        .r += pow(*CGlobals::EV_S.offset(i1 as isize) / EV_cut0, -2.0f64) - 1.0f64;
                    }
                }
                if 1.0e+3f64
                    < (*(*C
                        .offset((2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize))
                    .offset((2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize))
                    .r
                {
                    'port_c_scope_14439: {
                        'port_c_scope_14440: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_14488: {
                                    *(*C.offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                    *(*C.offset(j1 as isize)).offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = Complex(0.0f64, 0.0f64);
                                    *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                        .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                    *(*C.offset(j1 as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize) =
                                        Complex(0.0f64, 0.0f64);
                                }
                                j1 += 1;
                            }
                        }
                        *(*C.offset(
                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize,
                        ))
                        .offset(
                            (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int) as isize,
                        ) = Complex(1.0e+4f64, 0.0f64);
                        *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                            .offset((2 as ::core::ffi::c_int * i1) as isize) =
                            Complex(1.0e+4f64, 0.0f64);
                    }
                }
            }
            i1 += 1;
        }
    }
    n1 = 2 as ::core::ffi::c_int * n;
    if SCF_iter == 1 as ::core::ffi::c_int
        || CGlobals::rediagonalize_flag_overlap_matrix == 1 as ::core::ffi::c_int
    {
        'port_c_scope_14332: {
            MaxN = n1;
        }
    } else {
        'port_c_scope_14333: {
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n1 as ::core::ffi::c_double * 0.20f64;
            } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n1 as ::core::ffi::c_double * 0.40f64;
            }
            if lumos < 400.0f64 {
                lumos = 400.0f64;
            }
            MaxN = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                + lumos as ::core::ffi::c_int;
            if n1 < MaxN {
                MaxN = n1;
            }
            if CGlobals::cal_partial_charge != 0 {
                MaxN = n1;
            }
        }
    }
    if numprocs <= MaxN {
        'port_c_scope_14181: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_14251: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_14273: {
                        *is2.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie2.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_14182: {
            'port_c_scope_14183: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_14219: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_14184: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_14188: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_14165: {
            dtime(&raw mut etime);
            time2 += etime - stime;
        }
    }
    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }
    bcast_flag = 0 as ::core::ffi::c_int;
    if numprocs < n1 {
        Eigen_PHH(CGlobals::mpi_comm_level1, C, ko, n1, MaxN, bcast_flag);
    } else {
        EigenBand_lapack(C, ko, n1, MaxN, 1 as ::core::ffi::c_int);
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_14084: {
            'port_c_scope_14085: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= MaxN {
                    'port_c_scope_14089: {
                        printf(
                            b"  Eigenvalues of Kohn-Sham %2d  %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i1,
                            *ko.offset(i1 as isize),
                        );
                    }
                    i1 += 1;
                }
            }
        }
    }
    'port_c_scope_12569: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_14029: {
                'port_c_scope_14030: {
                    j1 = *is2.offset(myid as isize);
                    while j1 <= *ie2.offset(myid as isize) {
                        'port_c_scope_14034: {
                            *(*H.offset(j1 as isize)).offset(i1 as isize) =
                                *(*C.offset(i1 as isize)).offset(j1 as isize);
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_14011: {
            dtime(&raw mut etime);
            time3 += etime - stime;
        }
    }
    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }

    'port_c_scope_12572: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= n {
            'port_c_scope_13924: {
                'port_c_scope_13925: {
                    j1 = i1 + 1 as ::core::ffi::c_int;
                    while j1 <= n {
                        'port_c_scope_13929: {
                            tmp1 = *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize);
                            tmp2 = *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize);
                            *(*CGlobals::S.offset(i1 as isize)).offset(j1 as isize) = tmp2;
                            *(*CGlobals::S.offset(j1 as isize)).offset(i1 as isize) = tmp1;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_12573: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_13869: {
                'port_c_scope_13870: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_13874: {
                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).r = 0.0f64;
                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).i = 0.0f64;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_12574: {
        j1 = *is2.offset(myid as isize);
        while j1 <= *ie2.offset(myid as isize) {
            'port_c_scope_13598: {
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut sum_r0: ::core::ffi::c_double = 0.;
                    let mut sum_i0: ::core::ffi::c_double = 0.;
                    let mut sum_r1: ::core::ffi::c_double = 0.;
                    let mut sum_i1: ::core::ffi::c_double = 0.;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    'port_c_scope_13599: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_13603: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= n {
                                'port_c_scope_13607: {
                                    sum_r0 = 0.0f64;
                                    sum_i0 = 0.0f64;
                                    sum_r1 = 0.0f64;
                                    sum_i1 = 0.0f64;
                                    l1 = 1 as ::core::ffi::c_int;
                                    'port_c_scope_13613: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_13683: {
                                                sum_r0 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*H.offset(j1 as isize))
                                                        .offset(l1 as isize))
                                                    .r;
                                                sum_i0 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*H.offset(j1 as isize))
                                                        .offset(l1 as isize))
                                                    .i;
                                                l1 += 1;
                                                sum_r1 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*H.offset(j1 as isize))
                                                        .offset(l1 as isize))
                                                    .r;
                                                sum_i1 += *(*CGlobals::S.offset(i1 as isize))
                                                    .offset(l as isize)
                                                    * (*(*H.offset(j1 as isize))
                                                        .offset(l1 as isize))
                                                    .i;
                                                l1 += 1;
                                            }
                                            l += 1;
                                        }
                                    }
                                    (*(*C.offset(j1 as isize)).offset(i1 as isize)).r = sum_r0;
                                    (*(*C.offset(j1 as isize)).offset(i1 as isize)).i = sum_i0;
                                    (*(*C.offset(j1 as isize)).offset((i1 + n) as isize)).r =
                                        sum_r1;
                                    (*(*C.offset(j1 as isize)).offset((i1 + n) as isize)).i =
                                        sum_i1;
                                }
                                i1 += Nthrds;
                            }
                        }
                    }
                });
            }
            j1 += 1;
        }
    }
    BroadCast_ComplexMatrix(
        CGlobals::mpi_comm_level1,
        C,
        2 as ::core::ffi::c_int * n,
        is2,
        ie2,
        myid,
        numprocs,
        stat_send,
        request_send,
        request_recv,
    );
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_13553: {
            dtime(&raw mut etime);
            time4 += etime - stime;
        }
    }

    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12857: {
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }

            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 5.0f64;
            ChemP_MIN = -5.0f64;
            loop {
                'port_c_scope_13360: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    Num_State = 0.0f64;
                    'port_c_scope_13374: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= MaxN {
                            'port_c_scope_13425: {
                                x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * CGlobals::Beta;
                                if x <= -max_x {
                                    x = -max_x;
                                }
                                if max_x <= x {
                                    x = max_x;
                                }
                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                Num_State = Num_State + FermiF;
                                if 0.5f64 < FermiF {
                                    CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize] = i1;
                                }
                            }
                            i1 += 1;
                        }
                    }
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-14f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_13345: {
                    dtime(&raw mut etime);
                    time5 += etime - stime;
                }
            }
            let mut range_Ha: ::core::ffi::c_double =
                (CGlobals::CDDF_max_eV - CGlobals::CDDF_min_eV) / eV2Hartree;
            let mut p1: ::core::ffi::c_double = CGlobals::CDDF_AddMaxE / eV2Hartree;
            let mut k2: ::core::ffi::c_double = 0.;
            let mut k3: ::core::ffi::c_double = 0.;
            let mut FDFi: ::core::ffi::c_double = 0.;
            let mut FDFl: ::core::ffi::c_double = 0.;
            let mut x_cut: ::core::ffi::c_double = 30.0f64;
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_12870: {
                i = 0 as ::core::ffi::c_int;
                while i < MaxN {
                    'port_c_scope_13122: {
                        eig = *ko.offset((i + 1 as ::core::ffi::c_int) as isize);
                        x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                        if x < -x_cut {
                            FDFi = 1.0f64;
                        } else if x > x_cut {
                            FDFi = 0.0f64;
                        } else {
                            FDFi = 1.0f64 / (1.0f64 + exp(x));
                        }
                        'port_c_scope_13126: {
                            l = i + 1 as ::core::ffi::c_int;
                            while l < MaxN {
                                'port_c_scope_13130: {
                                    eig = *ko.offset((l + 1 as ::core::ffi::c_int) as isize);
                                    x = (eig - CGlobals::ChemP) * CGlobals::Beta;
                                    if x < -x_cut {
                                        FDFl = 1.0f64;
                                    } else if x > x_cut {
                                        FDFl = 0.0f64;
                                    } else {
                                        FDFl = 1.0f64 / (1.0f64 + exp(x));
                                    }
                                    k2 = FDFi - FDFl;
                                    k3 = fabs(
                                        *ko.offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - *ko.offset((l + 1 as ::core::ffi::c_int) as isize),
                                    );
                                    if k2 != 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                        && k3 <= range_Ha + p1
                                        && l > j
                                    {
                                        j = l;
                                    }
                                }
                                l += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if j > CGlobals::CDDF_max_unoccupied_state {
                'port_c_scope_13103: {
                    CGlobals::CDDF_max_unoccupied_state = j;
                }
            } else {
                'port_c_scope_13104: {
                    j = CGlobals::CDDF_max_unoccupied_state;
                }
            }
            MPI_Allreduce(
                &raw mut j as *const ::core::ffi::c_void,
                &raw mut CGlobals::CDDF_max_unoccupied_state as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_INT,
                MPI_MAX,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_12873: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= MaxN {
                    'port_c_scope_12990: {
                        x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * CGlobals::Beta;
                        if x <= -max_x {
                            x = -max_x;
                        }
                        if max_x <= x {
                            x = max_x;
                        }
                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                        *fd_dist.offset((i1 - 1 as ::core::ffi::c_int) as isize) = FermiF;
                    }
                    i1 += 1;
                }
            }
            'port_c_scope_12874: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 < 2 as ::core::ffi::c_int * n {
                    'port_c_scope_12917: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 < 2 as ::core::ffi::c_int * n {
                            *(*LCAO.offset(i1 as isize)).offset(j1 as isize) = Complex(
                                (*(*C.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                .r,
                                (*(*C.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                .i,
                            );
                            j1 += 1;
                        }
                    }
                    i1 += 1;
                }
            }
            Calc_band_optical_noncol_1(
                0.0f64,
                0.0f64,
                0.0f64,
                2 as ::core::ffi::c_int * n,
                ko,
                LCAO,
                fd_dist,
                CGlobals::ChemP,
            );

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_12878: {
                    dtime(&raw mut etime);
                    time6 += etime - stime;
                }
            }
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_12814: {
            printf(b"Cluster_DFT myid=%2d time1=%7.3f time2=%7.3f time3=%7.3f time4=%7.3f time5=%7.3f time6=%7.3f time7=%7.3f\n\0" as *const u8 as *const ::core::ffi::c_char, myid,time1,time2,time3,time4,time5,time6,time7);
            fflush(CGlobals::stdout);
        }
    }
    Calc_optical_noncol_2(2 as ::core::ffi::c_int * n, 1.0f64);
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_12585: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12748: {
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_12587: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12717: {
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is12 as *mut ::core::ffi::c_void);
    free(ie12 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(fd_dist as *mut ::core::ffi::c_void);
    'port_c_scope_12596: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < n2 {
            free(*LCAO.offset(i1 as isize) as *mut ::core::ffi::c_void);
            i1 += 1;
        }
    }
    free(LCAO as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}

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
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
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
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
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
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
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
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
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
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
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
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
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
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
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
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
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
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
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
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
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
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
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
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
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
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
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
pub struct ompi_request_t {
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

pub const YOUSO10: ::core::ffi::c_int = 500;

pub const fp_bsize: ::core::ffi::c_int = 2097152;

pub const Supported_MaxL: ::core::ffi::c_int = 4;
