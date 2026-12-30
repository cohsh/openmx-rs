// Original source: source/Cluster_DFT_Col.c.
// /**********************************************************************************
//   Cluster_DFT_Col.c:
//
//      Cluster_DFT_Col.c is a subroutine to perform cluster collinear calculations.
//
//   Log of Cluster_DFT_Col.c:
//
//      21/Feb./2019  Released by T. Ozaki
//
// **********************************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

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
    fn MPI_Comm_c2f(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_split(
        comm: MPI_Comm,
        color: ::core::ffi::c_int,
        key: ::core::ffi::c_int,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Isend(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
    ) -> ::core::ffi::c_int;
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Reduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
    fn Overlap_Cluster_Ss(
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster_Hs(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        Hs: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        spin: ::core::ffi::c_int,
        myworld1: ::core::ffi::c_int,
    );
    fn Calc_OLPmo(OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double);
    fn Eigen_lapack3(
        a: *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn weight_CWF2(
        e: ::core::ffi::c_double,
        ChemP: ::core::ffi::c_double,
        in0: ::core::ffi::c_double,
        in1: ::core::ffi::c_double,
        out0: ::core::ffi::c_double,
        out1: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn port_FermiFunc_scalar(
        x: ::core::ffi::c_double,
        spin: ::core::ffi::c_int,
        orb: ::core::ffi::c_int,
        index: *mut ::core::ffi::c_int,
        popn: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn dgetrf_(
        M: *mut INTEGER,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgetri_(
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn pdgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        ALPHA: *mut ::core::ffi::c_double,
        A: *mut ::core::ffi::c_double,
        IA: *mut ::core::ffi::c_int,
        JA: *mut ::core::ffi::c_int,
        DESCA: *mut ::core::ffi::c_int,
        B: *mut ::core::ffi::c_double,
        IB: *mut ::core::ffi::c_int,
        JB: *mut ::core::ffi::c_int,
        DESCB: *mut ::core::ffi::c_int,
        BETA: *mut ::core::ffi::c_double,
        C: *mut ::core::ffi::c_double,
        IC: *mut ::core::ffi::c_int,
        JC: *mut ::core::ffi::c_int,
        DESCC: *mut ::core::ffi::c_int,
    );
    fn Cblacs_barrier(_: ::core::ffi::c_int, _: *mut ::core::ffi::c_char);
    fn solve_evp_real_(
        n1: *mut ::core::ffi::c_int,
        n2: *mut ::core::ffi::c_int,
        Cs: *mut ::core::ffi::c_double,
        na_rows1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
    );
    fn elpa_solve_evp_real_2stage_double_impl_(
        n1: *mut ::core::ffi::c_int,
        n2: *mut ::core::ffi::c_int,
        Cs: *mut ::core::ffi::c_double,
        na_rows1: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        Ss: *mut ::core::ffi::c_double,
        na_rows2: *mut ::core::ffi::c_int,
        nblk: *mut ::core::ffi::c_int,
        na_cols1: *mut ::core::ffi::c_int,
        mpi_comm_rows_int: *mut ::core::ffi::c_int,
        mpi_comm_cols_int: *mut ::core::ffi::c_int,
        mpiworld: *mut ::core::ffi::c_int,
    );
    fn fftw_plan_dft_1d(
        n: ::core::ffi::c_int,
        r#in: *mut fftw_complex,
        out: *mut fftw_complex,
        sign: ::core::ffi::c_int,
        flags: ::core::ffi::c_uint,
    ) -> fftw_plan;
    fn fftw_execute(p: fftw_plan);
    fn fftw_free(p: *mut ::core::ffi::c_void);
    fn fftw_destroy_plan(p: fftw_plan);
    fn fftw_malloc(n: size_t) -> *mut ::core::ffi::c_void;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type EXX_t = EXX_Struct;
pub type fftw_complex = [::core::ffi::c_double; 2];
pub type fftw_plan = *mut fftw_plan_s;
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const MPI_IN_PLACE: *mut ::core::ffi::c_void =
    1 as ::core::ffi::c_int as *mut ::core::ffi::c_void;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut myworld1: ::core::ffi::c_int,
    mut NPROCS_ID1: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut MP: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut Ss: *mut ::core::ffi::c_double,
    mut Cs: *mut ::core::ffi::c_double,
    mut Hs: *mut ::core::ffi::c_double,
    mut CDM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut size_H1: ::core::ffi::c_int,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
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
    let mut time0: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut OneD_Mat1: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut my_sum: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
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
    let mut ID: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut world_Snd: ::core::ffi::c_int = 0;
    let mut world_Rcv: ::core::ffi::c_int = 0;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut file_EV: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".EV\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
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
    let mut time8: ::core::ffi::c_double = 0.;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut mpi_comm_rows: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_cols: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut mpi_comm_rows_int: ::core::ffi::c_int = 0;
    let mut mpi_comm_cols_int: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut il: ::core::ffi::c_int = 0;
    let mut jl: ::core::ffi::c_int = 0;
    let mut prow: ::core::ffi::c_int = 0;
    let mut pcol: ::core::ffi::c_int = 0;
    let mut brow: ::core::ffi::c_int = 0;
    let mut bcol: ::core::ffi::c_int = 0;
    let mut ZERO: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut ONE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut alpha: ::core::ffi::c_double = 1.0f64;
    let mut beta: ::core::ffi::c_double = 0.0f64;
    let mut LOCr: ::core::ffi::c_int = 0;
    let mut LOCc: ::core::ffi::c_int = 0;
    let mut node: ::core::ffi::c_int = 0;
    let mut irow: ::core::ffi::c_int = 0;
    let mut icol: ::core::ffi::c_int = 0;
    let mut C_spin_i1: ::core::ffi::c_double = 0.;
    let mut mC_spin_i1: ::core::ffi::c_double = 0.;
    let mut sp: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut Max_Num_Snd_EV: ::core::ffi::c_int = 0;
    let mut Max_Num_Rcv_EV: ::core::ffi::c_int = 0;
    let mut Num_Snd_EV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Num_Rcv_EV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Snd_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Snd_j: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Rcv_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut index_Rcv_j: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut EVec_Snd: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVec_Rcv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_10823: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_31298: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = n + 2 as ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Snd_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Num_Rcv_EV = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs1 as size_t),
    ) as *mut ::core::ffi::c_int;
    if SpinP_switch == 0 as ::core::ffi::c_int {
        spin_degeneracy = 2.0f64;
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        spin_degeneracy = 1.0f64;
    }
    TZ = 0.0f64;
    'port_c_scope_10832: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_31159: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    if numprocs1 <= n {
        'port_c_scope_31008: {
            av_num = n as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_31077: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_31099: {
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
        'port_c_scope_31009: {
            'port_c_scope_31010: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_31045: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_31011: {
                ID = n;
                while ID < numprocs1 {
                    'port_c_scope_31015: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_30985: {
            Overlap_Cluster_Ss(CntOLP, Cs, MP, myworld1);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 == 1 as ::core::ffi::c_int {
        'port_c_scope_30928: {
            Hamiltonian_Cluster_Hs(
                *nh.offset(0 as ::core::ffi::c_int as isize),
                Hs,
                MP,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
            );
        }
    } else {
        'port_c_scope_30929: {
            'port_c_scope_30930: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_30934: {
                        Hamiltonian_Cluster_Hs(*nh.offset(spin as isize), Hs, MP, spin, myworld1);
                    }
                    spin += 1;
                }
            }
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_30527: {
            MPI_Comm_split(
                *MPI_CommWD1.offset(myworld1 as isize),
                CGlobals::my_pcol,
                CGlobals::my_prow,
                &raw mut mpi_comm_rows,
            );
            MPI_Comm_split(
                *MPI_CommWD1.offset(myworld1 as isize),
                CGlobals::my_prow,
                CGlobals::my_pcol,
                &raw mut mpi_comm_cols,
            );
            mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
            mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
            if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_30785: {
                    solve_evp_real_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        (*ko.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        Ss,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                    );
                }
            } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
                'port_c_scope_30788: {
                    let mut mpiworld: ::core::ffi::c_int = 0;
                    mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                    elpa_solve_evp_real_2stage_double_impl_(
                        &raw mut n,
                        &raw mut n,
                        Cs,
                        &raw mut CGlobals::na_rows,
                        (*ko.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        Ss,
                        &raw mut CGlobals::na_rows,
                        &raw mut CGlobals::nblk,
                        &raw mut CGlobals::na_cols,
                        &raw mut mpi_comm_rows_int,
                        &raw mut mpi_comm_cols_int,
                        &raw mut mpiworld,
                    );
                }
            }
            MPI_Comm_free(&raw mut mpi_comm_rows);
            MPI_Comm_free(&raw mut mpi_comm_cols);
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_30728: {
                    'port_c_scope_30729: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= n {
                            'port_c_scope_30733: {
                                printf(
                                    b"  Eigenvalues of OLP  %2d  %18.15f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    l,
                                    *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(l as isize),
                                );
                                fflush(CGlobals::stdout);
                            }
                            l += 1;
                        }
                    }
                }
            }
            'port_c_scope_30537: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_30695: {
                        if *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize)
                            < 0.0f64
                        {
                            *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) =
                                1.0e-10f64;
                        }
                    }
                    l += 1;
                }
            }
            'port_c_scope_30538: {
                l = 1 as ::core::ffi::c_int;
                while l <= n {
                    'port_c_scope_30659: {
                        *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize) = 1.0f64
                            / sqrt(
                                *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize),
                            );
                    }
                    l += 1;
                }
            }
            'port_c_scope_30539: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::na_rows {
                    'port_c_scope_30560: {
                        'port_c_scope_30561: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::na_cols {
                                'port_c_scope_30565: {
                                    jg = CGlobals::np_cols * CGlobals::nblk * (j / CGlobals::nblk)
                                        + j % CGlobals::nblk
                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                            % CGlobals::np_cols
                                            * CGlobals::nblk
                                        + 1 as ::core::ffi::c_int;
                                    *Ss.offset((j * CGlobals::na_rows + i) as isize) = *Ss
                                        .offset((j * CGlobals::na_rows + i) as isize)
                                        * *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(jg as isize);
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
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_30361: {
            MaxN = n;
        }
    } else {
        'port_c_scope_30362: {
            if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n as ::core::ffi::c_double * 0.100f64;
            } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n as ::core::ffi::c_double * 0.200f64;
            } else if strcasecmp(
                mode,
                b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                lumos = n as ::core::ffi::c_double * 0.200f64;
            } else if strcasecmp(mode, b"xanes\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n as ::core::ffi::c_double * 0.200f64;
            } else if strcasecmp(mode, b"diag\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                lumos = n as ::core::ffi::c_double * 0.200f64;
            } else {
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
        'port_c_scope_30213: {
            av_num = MaxN as ::core::ffi::c_double / numprocs1 as ::core::ffi::c_double;
            'port_c_scope_30281: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs1 {
                    'port_c_scope_30303: {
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
        'port_c_scope_30214: {
            'port_c_scope_30215: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_30249: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_30216: {
                ID = MaxN;
                while ID < numprocs1 {
                    'port_c_scope_30220: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_10841: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_30187: {
                *Num_Snd_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *Num_Rcv_EV.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    'port_c_scope_10842: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::na_rows {
            'port_c_scope_30074: {
                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                    + i % CGlobals::nblk
                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows * CGlobals::nblk
                    + 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_30077: {
                    ID = 0 as ::core::ffi::c_int;
                    while ID < numprocs1 {
                        if *is2.offset(ID as isize) <= ig && ig <= *ie2.offset(ID as isize) {
                            po = 1 as ::core::ffi::c_int;
                            ID0 = ID;
                            break;
                        } else {
                            ID += 1;
                        }
                    }
                }
                if po == 1 as ::core::ffi::c_int {
                    *Num_Snd_EV.offset(ID0 as isize) += CGlobals::na_cols;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10843: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_29947: {
                IDS = (myid1 + ID) % numprocs1;
                IDR = (myid1 - ID + numprocs1) % numprocs1;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_29952: {
                        MPI_Isend(
                            Num_Snd_EV.offset(IDS as isize) as *mut ::core::ffi::c_int
                                as *const ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDS,
                            999 as ::core::ffi::c_int,
                            *MPI_CommWD1.offset(myworld1 as isize),
                            &raw mut request,
                        );
                        MPI_Recv(
                            Num_Rcv_EV.offset(IDR as isize) as *mut ::core::ffi::c_int
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            IDR,
                            999 as ::core::ffi::c_int,
                            *MPI_CommWD1.offset(myworld1 as isize),
                            &raw mut stat,
                        );
                        MPI_Wait(&raw mut request, &raw mut stat);
                    }
                } else {
                    'port_c_scope_29953: {
                        *Num_Rcv_EV.offset(IDR as isize) = *Num_Snd_EV.offset(IDS as isize);
                    }
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV = 0 as ::core::ffi::c_int;
    Max_Num_Rcv_EV = 0 as ::core::ffi::c_int;
    'port_c_scope_10846: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs1 {
            'port_c_scope_29891: {
                if Max_Num_Snd_EV < *Num_Snd_EV.offset(ID as isize) {
                    Max_Num_Snd_EV = *Num_Snd_EV.offset(ID as isize);
                }
                if Max_Num_Rcv_EV < *Num_Rcv_EV.offset(ID as isize) {
                    Max_Num_Rcv_EV = *Num_Rcv_EV.offset(ID as isize);
                }
            }
            ID += 1;
        }
    }
    Max_Num_Snd_EV += 1;
    Max_Num_Rcv_EV += 1;
    index_Snd_i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    index_Snd_j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    EVec_Snd = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Num_Snd_EV as size_t),
    ) as *mut ::core::ffi::c_double;
    index_Rcv_i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    index_Rcv_j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_int;
    EVec_Rcv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Num_Rcv_EV as size_t),
    ) as *mut ::core::ffi::c_double;
    if firsttime != 0 && CGlobals::memoryusage_fileout != 0 {
        'port_c_scope_29634: {
            PrintMemory(
                b"Cluster_DFT_Col: is1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: ie1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: Num_Snd_EV\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(numprocs1 as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Snd_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Snd_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Rcv_i\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: index_Rcv_j\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: EVec_Snd\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Snd_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Cluster_DFT_Col: EVec_Rcv\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Num_Rcv_EV as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    firsttime = 0 as ::core::ffi::c_int;
    spin = myworld1;
    loop {
        'port_c_scope_10859: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows_max * CGlobals::na_cols_max {
                'port_c_scope_29602: {
                    *Cs.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
        );
        'port_c_scope_10862: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows * CGlobals::na_cols {
                'port_c_scope_29528: {
                    *Hs.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        );
        'port_c_scope_10866: {
            i1 = 0 as ::core::ffi::c_int;
            while i1 <= n {
                'port_c_scope_29437: {
                    *(*ko.offset(spin as isize)).offset(i1 as isize) = 10000.0f64;
                }
                i1 += 1;
            }
        }
        MPI_Comm_split(
            *MPI_CommWD1.offset(myworld1 as isize),
            CGlobals::my_pcol,
            CGlobals::my_prow,
            &raw mut mpi_comm_rows,
        );
        MPI_Comm_split(
            *MPI_CommWD1.offset(myworld1 as isize),
            CGlobals::my_prow,
            CGlobals::my_pcol,
            &raw mut mpi_comm_cols,
        );
        mpi_comm_rows_int = MPI_Comm_c2f(mpi_comm_rows);
        mpi_comm_cols_int = MPI_Comm_c2f(mpi_comm_cols);
        if CGlobals::scf_eigen_lib_flag == 1 as ::core::ffi::c_int {
            'port_c_scope_29260: {
                solve_evp_real_(
                    &raw mut n,
                    &raw mut MaxN,
                    Hs,
                    &raw mut CGlobals::na_rows,
                    (*ko.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    Cs,
                    &raw mut CGlobals::na_rows,
                    &raw mut CGlobals::nblk,
                    &raw mut mpi_comm_rows_int,
                    &raw mut mpi_comm_cols_int,
                );
            }
        } else if CGlobals::scf_eigen_lib_flag == 2 as ::core::ffi::c_int {
            'port_c_scope_29263: {
                let mut mpiworld: ::core::ffi::c_int = 0;
                mpiworld = MPI_Comm_c2f(*MPI_CommWD1.offset(myworld1 as isize));
                elpa_solve_evp_real_2stage_double_impl_(
                    &raw mut n,
                    &raw mut MaxN,
                    Hs,
                    &raw mut CGlobals::na_rows,
                    (*ko.offset(spin as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    Cs,
                    &raw mut CGlobals::na_rows,
                    &raw mut CGlobals::nblk,
                    &raw mut CGlobals::na_cols,
                    &raw mut mpi_comm_rows_int,
                    &raw mut mpi_comm_cols_int,
                    &raw mut mpiworld,
                );
            }
        }
        MPI_Comm_free(&raw mut mpi_comm_rows);
        MPI_Comm_free(&raw mut mpi_comm_cols);
        'port_c_scope_10877: {
            i = 0 as ::core::ffi::c_int;
            while i < CGlobals::na_rows * CGlobals::na_cols {
                *Hs.offset(i as isize) = 0.0f64;
                i += 1;
            }
        }
        Cblacs_barrier(
            CGlobals::ictxt1,
            b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        );
        pdgemm_(
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"T\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut alpha,
            Cs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descC as *mut ::core::ffi::c_int,
            Ss,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descS as *mut ::core::ffi::c_int,
            &raw mut beta,
            Hs,
            &raw mut ONE,
            &raw mut ONE,
            &raw mut CGlobals::descH as *mut ::core::ffi::c_int,
        );
        'port_c_scope_10880: {
            ID = 0 as ::core::ffi::c_int;
            while ID < numprocs1 {
                'port_c_scope_28441: {
                    IDS = (myid1 + ID) % numprocs1;
                    IDR = (myid1 - ID + numprocs1) % numprocs1;
                    k = 0 as ::core::ffi::c_int;
                    'port_c_scope_28445: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::na_rows {
                            'port_c_scope_28906: {
                                ig = CGlobals::np_rows * CGlobals::nblk * (i / CGlobals::nblk)
                                    + i % CGlobals::nblk
                                    + (CGlobals::np_rows + CGlobals::my_prow) % CGlobals::np_rows
                                        * CGlobals::nblk
                                    + 1 as ::core::ffi::c_int;
                                if *is2.offset(IDS as isize) <= ig
                                    && ig <= *ie2.offset(IDS as isize)
                                {
                                    'port_c_scope_28910: {
                                        'port_c_scope_28911: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::na_cols {
                                                'port_c_scope_28915: {
                                                    jg = CGlobals::np_cols
                                                        * CGlobals::nblk
                                                        * (j / CGlobals::nblk)
                                                        + j % CGlobals::nblk
                                                        + (CGlobals::np_cols + CGlobals::my_pcol)
                                                            % CGlobals::np_cols
                                                            * CGlobals::nblk
                                                        + 1 as ::core::ffi::c_int;
                                                    *index_Snd_i.offset(k as isize) = ig;
                                                    *index_Snd_j.offset(k as isize) = jg;
                                                    *EVec_Snd.offset(k as isize) = *Hs.offset(
                                                        (j * CGlobals::na_rows + i) as isize,
                                                    );
                                                    k += 1;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if ID != 0 as ::core::ffi::c_int {
                        'port_c_scope_28538: {
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28861: {
                                    MPI_Isend(
                                        index_Snd_i as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28821: {
                                    MPI_Recv(
                                        index_Rcv_i as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28804: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28764: {
                                    MPI_Isend(
                                        index_Snd_j as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28723: {
                                    MPI_Recv(
                                        index_Rcv_j as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28706: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28666: {
                                    MPI_Isend(
                                        EVec_Snd as *const ::core::ffi::c_void,
                                        *Num_Snd_EV.offset(IDS as isize),
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDS,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut request,
                                    );
                                }
                            }
                            if *Num_Rcv_EV.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28626: {
                                    MPI_Recv(
                                        EVec_Rcv as *mut ::core::ffi::c_void,
                                        *Num_Rcv_EV.offset(IDR as isize),
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        999 as ::core::ffi::c_int,
                                        *MPI_CommWD1.offset(myworld1 as isize),
                                        &raw mut stat,
                                    );
                                }
                            }
                            if *Num_Snd_EV.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                                'port_c_scope_28607: {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_28539: {
                            'port_c_scope_28540: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *Num_Snd_EV.offset(IDS as isize) {
                                    'port_c_scope_28544: {
                                        *index_Rcv_i.offset(k as isize) =
                                            *index_Snd_i.offset(k as isize);
                                        *index_Rcv_j.offset(k as isize) =
                                            *index_Snd_j.offset(k as isize);
                                        *EVec_Rcv.offset(k as isize) = *EVec_Snd.offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_28447: {
                        k = 0 as ::core::ffi::c_int;
                        while k < *Num_Rcv_EV.offset(IDR as isize) {
                            'port_c_scope_28451: {
                                ig = *index_Rcv_i.offset(k as isize);
                                jg = *index_Rcv_j.offset(k as isize);
                                m = (jg - 1 as ::core::ffi::c_int)
                                    * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                        + 1 as ::core::ffi::c_int)
                                    + ig
                                    - *is2.offset(myid1 as isize);
                                *(*EVec1.offset(spin as isize)).offset(m as isize) =
                                    *EVec_Rcv.offset(k as isize);
                            }
                            k += 1;
                        }
                    }
                }
                ID += 1;
            }
        }
        if !(SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
        Hamiltonian_Cluster_Hs(*nh.offset(spin as isize), Hs, MP, spin, spin);
    }
    'port_c_scope_10884: {
        sp = 0 as ::core::ffi::c_int;
        while sp <= SpinP_switch {
            'port_c_scope_28328: {
                MPI_Bcast(
                    (*ko.offset(sp as isize)).offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    MaxN,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    *Comm_World_StartID1.offset(sp as isize),
                    CGlobals::mpi_comm_level1,
                );
            }
            sp += 1;
        }
    }
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11047: {
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_28241: {
                    'port_c_scope_28242: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= MaxN {
                            'port_c_scope_28246: {
                                if SpinP_switch == 0 as ::core::ffi::c_int {
                                    printf(
                                        b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                    );
                                } else {
                                    printf(
                                        b"  Eigenvalues of Kohn-Sham %2d %15.12f %15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                        *(*ko.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize),
                                    );
                                }
                            }
                            i1 += 1;
                        }
                    }
                }
            }
            if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                'port_c_scope_27502: {
                    'port_c_scope_27994: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_28015: {
                                po = 0 as ::core::ffi::c_int;
                                loopN = 0 as ::core::ffi::c_int;
                                ChemP_MAX = 30.0f64;
                                ChemP_MIN = -30.0f64;
                                loop {
                                    'port_c_scope_28043: {
                                        CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                                        Num_State = 0.0f64;
                                        'port_c_scope_28055: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= MaxN {
                                                'port_c_scope_28132: {
                                                    x = (*(*ko.offset(spin as isize))
                                                        .offset(i1 as isize)
                                                        - CGlobals::ChemP)
                                                        * CGlobals::Beta;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                    Num_State += FermiF;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        Dnum = CGlobals::HOMO_XANES[spin as usize]
                                            as ::core::ffi::c_double
                                            - Num_State;
                                        if 0.0f64 <= Dnum {
                                            ChemP_MIN = CGlobals::ChemP;
                                        } else {
                                            ChemP_MAX = CGlobals::ChemP;
                                        }
                                        if fabs(Dnum) < 1.0e-12f64 {
                                            po = 1 as ::core::ffi::c_int;
                                        }
                                        if myid1 == Host_ID
                                            && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                                        {
                                            'port_c_scope_28064: {
                                                printf(
                                                    b"spin=%2d ChemP=%15.12f HOMO_XANES=%2d Num_state=%15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    spin,
                                                    CGlobals::ChemP,
                                                    CGlobals::HOMO_XANES[spin as usize],
                                                    Num_State,
                                                );
                                            }
                                        }
                                        loopN += 1;
                                    }
                                    if !(po == 0 as ::core::ffi::c_int
                                        && loopN < 1000 as ::core::ffi::c_int)
                                    {
                                        break;
                                    }
                                }
                                CGlobals::ChemP_XANES[spin as usize] = CGlobals::ChemP;
                                CGlobals::Cluster_HOMO[spin as usize] =
                                    CGlobals::HOMO_XANES[spin as usize];
                            }
                            spin += 1;
                        }
                    }
                    CGlobals::ChemP = 0.5f64
                        * (CGlobals::ChemP_XANES[0 as ::core::ffi::c_int as usize]
                            + CGlobals::ChemP_XANES[1 as ::core::ffi::c_int as usize]);
                }
            } else {
                'port_c_scope_27503: {
                    let mut Beta_trial1: ::core::ffi::c_double = 0.;
                    Beta_trial1 = 1.0f64 / kB / (1200.0f64 / eV2Hartree);
                    po = 0 as ::core::ffi::c_int;
                    loopN = 0 as ::core::ffi::c_int;
                    ChemP_MAX = 30.0f64;
                    ChemP_MIN = -30.0f64;
                    loop {
                        'port_c_scope_27771: {
                            CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                            Num_State = 0.0f64;
                            'port_c_scope_27783: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= SpinP_switch {
                                    'port_c_scope_27852: {
                                        'port_c_scope_27853: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= MaxN {
                                                'port_c_scope_27857: {
                                                    x = (*(*ko.offset(spin as isize))
                                                        .offset(i1 as isize)
                                                        - CGlobals::ChemP)
                                                        * Beta_trial1;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                    Num_State =
                                                        Num_State + spin_degeneracy * FermiF;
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
                            if fabs(Dnum) < 1.0e-12f64 {
                                po = 1 as ::core::ffi::c_int;
                            }
                            if myid1 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                            {
                                'port_c_scope_27792: {
                                    printf(
                                        b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::ChemP,
                                        TZ,
                                        Num_State,
                                    );
                                }
                            }
                            loopN += 1;
                        }
                        if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    po = 0 as ::core::ffi::c_int;
                    loopN = 0 as ::core::ffi::c_int;
                    ChemP_MAX = 30.0f64;
                    ChemP_MIN = -30.0f64;
                    loop {
                        'port_c_scope_27547: {
                            if loopN != 0 as ::core::ffi::c_int {
                                'port_c_scope_27743: {
                                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                                }
                            }
                            Num_State = 0.0f64;
                            'port_c_scope_27560: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= SpinP_switch {
                                    'port_c_scope_27634: {
                                        'port_c_scope_27635: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= MaxN {
                                                'port_c_scope_27639: {
                                                    x = (*(*ko.offset(spin as isize))
                                                        .offset(i1 as isize)
                                                        - CGlobals::ChemP)
                                                        * CGlobals::Beta;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                    Num_State =
                                                        Num_State + spin_degeneracy * FermiF;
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
                            if fabs(Dnum) < 1.0e-12f64 {
                                po = 1 as ::core::ffi::c_int;
                            }
                            if myid1 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                            {
                                'port_c_scope_27569: {
                                    printf(
                                        b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::ChemP,
                                        TZ,
                                        Num_State,
                                    );
                                }
                            }
                            loopN += 1;
                        }
                        if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_27535: {
                            printf(
                                b"  ChemP=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                            );
                        }
                    }
                }
            }
            *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            'port_c_scope_19421: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_27354: {
                        'port_c_scope_27355: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= MaxN {
                                'port_c_scope_27359: {
                                    if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                                        x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                            - CGlobals::ChemP_XANES[spin as usize])
                                            * CGlobals::Beta;
                                    } else {
                                        x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                            - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                    }
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    FermiF = port_FermiFunc_scalar(x, spin, i1, &raw mut po, &raw mut x);
                                    *Eele0.offset(spin as isize) +=
                                        *(*ko.offset(spin as isize)).offset(i1 as isize) * FermiF;
                                }
                                i1 += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_27336: {
                    *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele0.offset(0 as ::core::ffi::c_int as isize);
                }
            }
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_27187: {
                    if (CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                        - CGlobals::num_HOMOs
                        + 1 as ::core::ffi::c_int)
                        < 1 as ::core::ffi::c_int
                    {
                        CGlobals::num_HOMOs =
                            CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
                    }
                    if CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                        + CGlobals::num_LUMOs
                        > MaxN
                    {
                        CGlobals::num_LUMOs =
                            MaxN - CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
                    }
                }
            } else if SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_27190: {
                    if (CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                        - CGlobals::num_HOMOs
                        + 1 as ::core::ffi::c_int)
                        < 1 as ::core::ffi::c_int
                    {
                        CGlobals::num_HOMOs =
                            CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
                    }
                    if (CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize]
                        - CGlobals::num_HOMOs
                        + 1 as ::core::ffi::c_int)
                        < 1 as ::core::ffi::c_int
                    {
                        CGlobals::num_HOMOs =
                            CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize];
                    }
                    if CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize]
                        + CGlobals::num_LUMOs
                        > MaxN
                    {
                        CGlobals::num_LUMOs =
                            MaxN - CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
                    }
                    if CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize]
                        + CGlobals::num_LUMOs
                        > MaxN
                    {
                        CGlobals::num_LUMOs =
                            MaxN - CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize];
                    }
                }
            }
            if myid0 == Host_ID {
                'port_c_scope_27127: {
                    if SpinP_switch == 0 as ::core::ffi::c_int
                        && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                    {
                        'port_c_scope_27130: {
                            printf(
                                b"  HOMO = %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                            );
                        }
                    } else if SpinP_switch == 1 as ::core::ffi::c_int
                        && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                    {
                        'port_c_scope_27133: {
                            printf(
                                b"  HOMO for up-spin   = %2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                            );
                            printf(
                                b"  HOMO for down-spin = %2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize],
                            );
                        }
                    }
                }
            }
            if CGlobals::MO_fileout == 1 as ::core::ffi::c_int {
                'port_c_scope_25948: {
                    let mut array0: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    let mut is3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut ie3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut numprocs3: ::core::ffi::c_int = 0;
                    let mut ID1: ::core::ffi::c_int = 0;
                    array0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    is3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    ie3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_25955: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_26540: {
                                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                                if numprocs3 <= MaxN {
                                    'port_c_scope_26924: {
                                        av_num = MaxN as ::core::ffi::c_double
                                            / numprocs3 as ::core::ffi::c_double;
                                        'port_c_scope_26992: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < numprocs3 {
                                                'port_c_scope_27014: {
                                                    *is3.offset(ID as isize) = (av_num
                                                        * ID as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) = (av_num
                                                        * (ID + 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        *is3.offset(0 as ::core::ffi::c_int as isize) =
                                            1 as ::core::ffi::c_int;
                                        *ie3.offset(
                                            (numprocs3 - 1 as ::core::ffi::c_int) as isize,
                                        ) = MaxN;
                                    }
                                } else {
                                    'port_c_scope_26925: {
                                        'port_c_scope_26926: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < MaxN {
                                                'port_c_scope_26960: {
                                                    *is3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        'port_c_scope_26927: {
                                            ID = MaxN;
                                            while ID < numprocs3 {
                                                'port_c_scope_26931: {
                                                    *is3.offset(ID as isize) =
                                                        1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_26543: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::num_HOMOs {
                                        'port_c_scope_26547: {
                                            j1 = CGlobals::Cluster_HOMO[spin as usize] - j;
                                            (*(*(*(*(*CGlobals::HOMOs_Coef
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r = *(*ko.offset(spin as isize)).offset(j1 as isize);
                                            if numprocs0 == 1 as ::core::ffi::c_int {
                                                'port_c_scope_26663: {
                                                    'port_c_scope_26814: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < n {
                                                            'port_c_scope_26818: {
                                                                m = k
                                                                    * (*ie2.offset(myid1 as isize)
                                                                        - *is2.offset(
                                                                            myid1 as isize,
                                                                        )
                                                                        + 1 as ::core::ffi::c_int)
                                                                    + j1
                                                                    - 1 as ::core::ffi::c_int;
                                                                *array0.offset(k as isize) =
                                                                    *(*EVec1.offset(spin as isize))
                                                                        .offset(m as isize);
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_26664: {
                                                    po = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_26666: {
                                                        ID = 0 as ::core::ffi::c_int;
                                                        while ID < numprocs3 {
                                                            if *is3.offset(ID as isize) <= j1
                                                                && j1 <= *ie3.offset(ID as isize)
                                                            {
                                                                po = 1 as ::core::ffi::c_int;
                                                                ID0 = ID;
                                                                break;
                                                            } else {
                                                                ID += 1;
                                                            }
                                                        }
                                                    }
                                                    ID1 = *Comm_World_StartID1
                                                        .offset(spin as isize)
                                                        + ID0;
                                                    if myid0 == ID1 {
                                                        'port_c_scope_26690: {
                                                            'port_c_scope_26691: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < n {
                                                                    'port_c_scope_26695: {
                                                                        m = k * (*ie2.offset(
                                                                            myid1 as isize,
                                                                        ) - *is2.offset(
                                                                            myid1 as isize,
                                                                        ) + 1
                                                                            as ::core::ffi::c_int)
                                                                            + j1
                                                                            - *is3.offset(
                                                                                ID0 as isize,
                                                                            );
                                                                        *array0
                                                                            .offset(k as isize) =
                                                                            *(*EVec1.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(m as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    MPI_Bcast(
                                                        array0 as *mut ::core::ffi::c_void,
                                                        n,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        ID1,
                                                        CGlobals::mpi_comm_level1,
                                                    );
                                                }
                                            }
                                            'port_c_scope_26551: {
                                                GA_AN = 1 as ::core::ffi::c_int;
                                                while GA_AN <= CGlobals::atomnum {
                                                    'port_c_scope_26555: {
                                                        wanA = *CGlobals::WhatSpecies
                                                            .offset(GA_AN as isize);
                                                        tnoA = *CGlobals::Spe_Total_CNO
                                                            .offset(wanA as isize);
                                                        Anum = *MP.offset(GA_AN as isize);
                                                        'port_c_scope_26559: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_26563: {
                                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(spin as isize))
                                                                        .offset(j as isize))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(i as isize))
                                                                        .r = *array0
                                                                        .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(j as isize))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(i as isize))
                                                                    .i = 0.0f64;
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    GA_AN += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_25956: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_25984: {
                                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                                if numprocs3 <= MaxN {
                                    'port_c_scope_26373: {
                                        av_num = MaxN as ::core::ffi::c_double
                                            / numprocs3 as ::core::ffi::c_double;
                                        'port_c_scope_26442: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < numprocs3 {
                                                'port_c_scope_26464: {
                                                    *is3.offset(ID as isize) = (av_num
                                                        * ID as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) = (av_num
                                                        * (ID + 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        *is3.offset(0 as ::core::ffi::c_int as isize) =
                                            1 as ::core::ffi::c_int;
                                        *ie3.offset(
                                            (numprocs3 - 1 as ::core::ffi::c_int) as isize,
                                        ) = MaxN;
                                    }
                                } else {
                                    'port_c_scope_26374: {
                                        'port_c_scope_26375: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < MaxN {
                                                'port_c_scope_26410: {
                                                    *is3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        'port_c_scope_26376: {
                                            ID = MaxN;
                                            while ID < numprocs3 {
                                                'port_c_scope_26380: {
                                                    *is3.offset(ID as isize) =
                                                        1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        -(2 as ::core::ffi::c_int);
                                                }
                                                ID += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_25987: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::num_LUMOs {
                                        'port_c_scope_25991: {
                                            j1 = CGlobals::Cluster_HOMO[spin as usize]
                                                + 1 as ::core::ffi::c_int
                                                + j;
                                            (*(*(*(*(*CGlobals::LUMOs_Coef
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(spin as isize))
                                            .offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r = *(*ko.offset(spin as isize)).offset(j1 as isize);
                                            if numprocs0 == 1 as ::core::ffi::c_int {
                                                'port_c_scope_26108: {
                                                    'port_c_scope_26261: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < n {
                                                            'port_c_scope_26265: {
                                                                m = k
                                                                    * (*ie2.offset(myid1 as isize)
                                                                        - *is2.offset(
                                                                            myid1 as isize,
                                                                        )
                                                                        + 1 as ::core::ffi::c_int)
                                                                    + j1
                                                                    - 1 as ::core::ffi::c_int;
                                                                *array0.offset(k as isize) =
                                                                    *(*EVec1.offset(spin as isize))
                                                                        .offset(m as isize);
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_26109: {
                                                    po = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_26111: {
                                                        ID = 0 as ::core::ffi::c_int;
                                                        while ID < numprocs3 {
                                                            if *is3.offset(ID as isize) <= j1
                                                                && j1 <= *ie3.offset(ID as isize)
                                                            {
                                                                po = 1 as ::core::ffi::c_int;
                                                                ID0 = ID;
                                                                break;
                                                            } else {
                                                                ID += 1;
                                                            }
                                                        }
                                                    }
                                                    ID1 = *Comm_World_StartID1
                                                        .offset(spin as isize)
                                                        + ID0;
                                                    if myid0 == ID1 {
                                                        'port_c_scope_26136: {
                                                            'port_c_scope_26137: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < n {
                                                                    'port_c_scope_26141: {
                                                                        m = k * (*ie2.offset(
                                                                            myid1 as isize,
                                                                        ) - *is2.offset(
                                                                            myid1 as isize,
                                                                        ) + 1
                                                                            as ::core::ffi::c_int)
                                                                            + j1
                                                                            - *is3.offset(
                                                                                ID0 as isize,
                                                                            );
                                                                        *array0
                                                                            .offset(k as isize) =
                                                                            *(*EVec1.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(m as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    MPI_Bcast(
                                                        array0 as *mut ::core::ffi::c_void,
                                                        n,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        ID1,
                                                        CGlobals::mpi_comm_level1,
                                                    );
                                                }
                                            }
                                            'port_c_scope_25995: {
                                                GA_AN = 1 as ::core::ffi::c_int;
                                                while GA_AN <= CGlobals::atomnum {
                                                    'port_c_scope_25999: {
                                                        wanA = *CGlobals::WhatSpecies
                                                            .offset(GA_AN as isize);
                                                        tnoA = *CGlobals::Spe_Total_CNO
                                                            .offset(wanA as isize);
                                                        Anum = *MP.offset(GA_AN as isize);
                                                        'port_c_scope_26003: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_26007: {
                                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(spin as isize))
                                                                        .offset(j as isize))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(i as isize))
                                                                        .r = *array0
                                                                        .offset((Anum + i - 1 as ::core::ffi::c_int) as isize);
                                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(j as isize))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(i as isize))
                                                                    .i = 0.0f64;
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    GA_AN += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    free(ie3 as *mut ::core::ffi::c_void);
                    free(is3 as *mut ::core::ffi::c_void);
                    free(array0 as *mut ::core::ffi::c_void);
                }
            }
            time6 += Calc_DM_Cluster_collinear(
                myid0,
                numprocs0,
                myid1,
                numprocs1,
                myworld1,
                size_H1,
                is2,
                ie2,
                MP,
                n,
                MPI_CommWD1,
                Comm_World_StartID1,
                CDM,
                EDM,
                ko,
                CDM1,
                EDM1,
                PDM1,
                Work1,
                EVec1,
                SP_NZeros,
                SP_Atoms,
            );
            if strcasecmp(mode, b"ParDM\0" as *const u8 as *const ::core::ffi::c_char)
                == 0 as ::core::ffi::c_int
            {
                'port_c_scope_21635: {
                    time6 += Calc_ParDM_Cluster_collinear(
                        myid0,
                        numprocs0,
                        myid1,
                        numprocs1,
                        myworld1,
                        size_H1,
                        is2,
                        ie2,
                        MP,
                        n,
                        MPI_CommWD1,
                        Comm_World_StartID1,
                        CGlobals::ParDM,
                        ko,
                        CDM1,
                        Work1,
                        EVec1,
                        SP_NZeros,
                        SP_Atoms,
                    );
                }
            }
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_19430: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_21446: {
                        'port_c_scope_21447: {
                            MA_AN = 1 as ::core::ffi::c_int;
                            while MA_AN <= CGlobals::Matomnum {
                                'port_c_scope_21451: {
                                    GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_21455: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_21459: {
                                                wanB = *CGlobals::WhatSpecies.offset(
                                                    *(*CGlobals::natn.offset(GA_AN as isize))
                                                        .offset(j as isize)
                                                        as isize,
                                                );
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_21462: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < tnoA {
                                                        'port_c_scope_21466: {
                                                            'port_c_scope_21467: {
                                                                l = 0 as ::core::ffi::c_int;
                                                                while l < tnoB {
                                                                    'port_c_scope_21471: {
                                                                        My_Eele1[spin as usize]
                                                                            += *(*(*(*(*CDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*nh.offset(spin as isize)).offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize);
                                                                    }
                                                                    l += 1;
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
                                MA_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            'port_c_scope_19431: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch {
                    'port_c_scope_21398: {
                        MPI_Allreduce(
                            (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                as MPI_Op,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                    spin += 1;
                }
            }
            if SpinP_switch == 0 as ::core::ffi::c_int {
                *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                    *Eele1.offset(0 as ::core::ffi::c_int as isize);
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_21338: {
                    printf(
                        b"Eele0[0]=%15.12f Eele0[1]=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele0.offset(1 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele1[0]=%15.12f Eele1[1]=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }
            if myid0 == Host_ID {
                'port_c_scope_21045: {
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b"%s%s.EV\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp_EV = fopen(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_EV.is_null() {
                        'port_c_scope_21055: {
                            setvbuf(
                                fp_EV,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"            Eigenvalues (Hartree) for SCF KS-eq.           \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                            );
                            fprintf(
                                fp_EV,
                                b"   Number of States             = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Num_State,
                            );
                            if SpinP_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_21164: {
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                                    );
                                }
                            } else if SpinP_switch == 1 as ::core::ffi::c_int {
                                'port_c_scope_21167: {
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO for up-spin   = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                                    );
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO for down-spin = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize],
                                    );
                                }
                            }
                            fprintf(
                                fp_EV,
                                b"   Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"                Up-spin            Down-spin\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_21068: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= MaxN {
                                    'port_c_scope_21072: {
                                        if SpinP_switch == 0 as ::core::ffi::c_int {
                                            fprintf(
                                                fp_EV,
                                                b"      %5d %18.14f %18.14f\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i1,
                                                *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i1 as isize),
                                                *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i1 as isize),
                                            );
                                        } else if SpinP_switch == 1 as ::core::ffi::c_int {
                                            fprintf(
                                                fp_EV,
                                                b"      %5d %18.14f %18.14f\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i1,
                                                *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i1 as isize),
                                                *(*ko.offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(i1 as isize),
                                            );
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                    }
                    fclose(fp_EV);
                }
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_fileout {
                'port_c_scope_19458: {
                    if myid0 == Host_ID {
                        'port_c_scope_20985: {
                            sprintf(
                                &raw mut file_EV as *mut ::core::ffi::c_char,
                                b"%s%s.EV\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            );
                            fp_EV = fopen(
                                &raw mut file_EV as *mut ::core::ffi::c_char,
                                b"a\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp_EV.is_null() {
                                'port_c_scope_20989: {
                                    setvbuf(
                                        fp_EV,
                                        &raw mut buf as *mut ::core::ffi::c_char,
                                        _IOFBF,
                                        fp_bsize as size_t,
                                    );
                                }
                            } else {
                                'port_c_scope_20990: {
                                    printf(
                                        b"Failure of saving the EV file.\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                    }
                    if myid0 == Host_ID {
                        'port_c_scope_20842: {
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"  Eigenvalues (Hartree) and Eigenvectors for SCF KS-eq.  \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(
                                fp_EV,
                                b"***********************************************************\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fprintf(fp_EV, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                            );
                            if SpinP_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_20870: {
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                                    );
                                }
                            } else if SpinP_switch == 1 as ::core::ffi::c_int {
                                'port_c_scope_20873: {
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO for up-spin   = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize],
                                    );
                                    fprintf(
                                        fp_EV,
                                        b"   HOMO for down-spin = %2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        CGlobals::Cluster_HOMO[1 as ::core::ffi::c_int as usize],
                                    );
                                }
                            }
                            fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_EV,
                                b"   LCAO coefficients for up (U) and down (D) spins\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    let mut array0: *mut ::core::ffi::c_double =
                        ::core::ptr::null_mut::<::core::ffi::c_double>();
                    let mut is3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut ie3: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut numprocs3: ::core::ffi::c_int = 0;
                    let mut ID1: ::core::ffi::c_int = 0;
                    array0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t)
                            .wrapping_mul(7 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    is3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    ie3 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(numprocs0 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    num0 = 6 as ::core::ffi::c_int;
                    num1 = MaxN / num0
                        + 1 as ::core::ffi::c_int
                            * (MaxN % num0 != 0 as ::core::ffi::c_int) as ::core::ffi::c_int;
                    'port_c_scope_19469: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_19510: {
                                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                                if numprocs3 <= MaxN {
                                    'port_c_scope_20616: {
                                        av_num = MaxN as ::core::ffi::c_double
                                            / numprocs3 as ::core::ffi::c_double;
                                        'port_c_scope_20685: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < numprocs3 {
                                                'port_c_scope_20707: {
                                                    *is3.offset(ID as isize) = (av_num
                                                        * ID as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) = (av_num
                                                        * (ID + 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double)
                                                        as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        *is3.offset(0 as ::core::ffi::c_int as isize) =
                                            1 as ::core::ffi::c_int;
                                        *ie3.offset(
                                            (numprocs3 - 1 as ::core::ffi::c_int) as isize,
                                        ) = MaxN;
                                    }
                                } else {
                                    'port_c_scope_20617: {
                                        'port_c_scope_20618: {
                                            ID = 0 as ::core::ffi::c_int;
                                            while ID < MaxN {
                                                'port_c_scope_20653: {
                                                    *is3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        ID + 1 as ::core::ffi::c_int;
                                                }
                                                ID += 1;
                                            }
                                        }
                                        'port_c_scope_20619: {
                                            ID = MaxN;
                                            while ID < numprocs3 {
                                                'port_c_scope_20623: {
                                                    *is3.offset(ID as isize) =
                                                        1 as ::core::ffi::c_int;
                                                    *ie3.offset(ID as isize) =
                                                        -(2 as ::core::ffi::c_int);
                                                }
                                                ID += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_19513: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= num1 {
                                        'port_c_scope_19517: {
                                            if myid0 == Host_ID {
                                                'port_c_scope_20438: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    'port_c_scope_20440: {
                                                        i1 = -(1 as ::core::ffi::c_int);
                                                        while i1 <= 0 as ::core::ffi::c_int {
                                                            'port_c_scope_20444: {
                                                                if i1 == -(1 as ::core::ffi::c_int)
                                                                {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"                     \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                } else if i1
                                                                    == 0 as ::core::ffi::c_int
                                                                {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"                      \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                                'port_c_scope_20446: {
                                                                    j = 1 as ::core::ffi::c_int;
                                                                    while j <= num0 {
                                                                        'port_c_scope_20471: {
                                                                            j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                            if j1 <= MaxN {
                                                                                'port_c_scope_20475: {
                                                                                    if i1 == -(1 as ::core::ffi::c_int) {
                                                                                        'port_c_scope_20478: {
                                                                                            if spin == 0 as ::core::ffi::c_int {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b" %5d (U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    j1,
                                                                                                );
                                                                                            } else if spin == 1 as ::core::ffi::c_int {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b" %5d (D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    j1,
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                    } else if i1 == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_20481: {
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                *(*ko.offset(spin as isize)).offset(j1 as isize),
                                                                                            );
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                                fprintf(
                                                                    fp_EV,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                                if i1 == 0 as ::core::ffi::c_int {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            if numprocs0 == 1 as ::core::ffi::c_int {
                                                'port_c_scope_20122: {
                                                    'port_c_scope_20333: {
                                                        j = 1 as ::core::ffi::c_int;
                                                        while j <= num0 {
                                                            'port_c_scope_20337: {
                                                                j1 = num0
                                                                    * (i - 1 as ::core::ffi::c_int)
                                                                    + j;
                                                                if j1 <= MaxN {
                                                                    'port_c_scope_20341: {
                                                                        'port_c_scope_20342: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < n {
                                                                                'port_c_scope_20346: {
                                                                                    m = k
                                                                                        * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                                                                            + 1 as ::core::ffi::c_int) + j1 - 1 as ::core::ffi::c_int;
                                                                                    *array0
                                                                                        .offset(((j - 1 as ::core::ffi::c_int) * n + k) as isize) = *(*EVec1
                                                                                        .offset(spin as isize))
                                                                                        .offset(m as isize);
                                                                                }
                                                                                k += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_20123: {
                                                    'port_c_scope_20124: {
                                                        j = 1 as ::core::ffi::c_int;
                                                        while j <= num0 {
                                                            'port_c_scope_20128: {
                                                                j1 = num0
                                                                    * (i - 1 as ::core::ffi::c_int)
                                                                    + j;
                                                                po = 0 as ::core::ffi::c_int;
                                                                'port_c_scope_20131: {
                                                                    ID = 0 as ::core::ffi::c_int;
                                                                    while ID < numprocs3 {
                                                                        if *is3.offset(ID as isize)
                                                                            <= j1
                                                                            && j1
                                                                                <= *ie3.offset(
                                                                                    ID as isize,
                                                                                )
                                                                        {
                                                                            po = 1 as ::core::ffi::c_int;
                                                                            ID0 = ID;
                                                                            break;
                                                                        } else {
                                                                            ID += 1;
                                                                        }
                                                                    }
                                                                }
                                                                ID1 = *Comm_World_StartID1
                                                                    .offset(spin as isize)
                                                                    + ID0;
                                                                if j1 <= MaxN {
                                                                    'port_c_scope_20135: {
                                                                        if myid0 == ID1 {
                                                                            'port_c_scope_20169: {
                                                                                'port_c_scope_20170: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < n {
                                                                                        'port_c_scope_20174: {
                                                                                            m = k
                                                                                                * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                                                                                    + 1 as ::core::ffi::c_int) + j1
                                                                                                - *is3.offset(ID0 as isize);
                                                                                            *array0
                                                                                                .offset(((j - 1 as ::core::ffi::c_int) * n + k) as isize) = *(*EVec1
                                                                                                .offset(spin as isize))
                                                                                                .offset(m as isize);
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        MPI_Bcast(
                                                                            array0
                                                                                .offset(((j - 1 as ::core::ffi::c_int) * n) as isize)
                                                                                as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                            n,
                                                                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                                                                as MPI_Datatype,
                                                                            ID1,
                                                                            CGlobals::mpi_comm_level1,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            Name_Angular[0 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"s          \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"px         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"py         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"pz         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"d3z^2-r^2  \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"dx^2-y^2   \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"dxy        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"dxz        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"dyz        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"f5z^2-3r^2 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"f5xz^2-xr^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"f5yz^2-yr^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"fzx^2-zy^2 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"fxyz       \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [5 as ::core::ffi::c_int as usize] =
                                                b"fx^3-3*xy^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [6 as ::core::ffi::c_int as usize] =
                                                b"f3yx^2-y^3 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"g1         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"g2         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"g3         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"g4         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"g5         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [5 as ::core::ffi::c_int as usize] =
                                                b"g6         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [6 as ::core::ffi::c_int as usize] =
                                                b"g7         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [7 as ::core::ffi::c_int as usize] =
                                                b"g8         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [8 as ::core::ffi::c_int as usize] =
                                                b"g9         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[0 as ::core::ffi::c_int as usize] =
                                                b"0\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[1 as ::core::ffi::c_int as usize] =
                                                b"1\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[2 as ::core::ffi::c_int as usize] =
                                                b"2\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[3 as ::core::ffi::c_int as usize] =
                                                b"3\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[4 as ::core::ffi::c_int as usize] =
                                                b"4\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[5 as ::core::ffi::c_int as usize] =
                                                b"5\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            if myid0 == Host_ID {
                                                'port_c_scope_19553: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    'port_c_scope_19555: {
                                                        Gc_AN = 1 as ::core::ffi::c_int;
                                                        while Gc_AN <= CGlobals::atomnum {
                                                            'port_c_scope_19559: {
                                                                wan1 = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                'port_c_scope_19561: {
                                                                    l = 0 as ::core::ffi::c_int;
                                                                    while l <= Supported_MaxL {
                                                                        'port_c_scope_19565: {
                                                                            'port_c_scope_19566: {
                                                                                mul = 0 as ::core::ffi::c_int;
                                                                                while mul
                                                                                    < *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                                                        .offset(l as isize)
                                                                                {
                                                                                    'port_c_scope_19570: {
                                                                                        'port_c_scope_19571: {
                                                                                            m = 0 as ::core::ffi::c_int;
                                                                                            while m
                                                                                                < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_19575: {
                                                                                                    if l == 0 as ::core::ffi::c_int
                                                                                                        && mul == 0 as ::core::ffi::c_int
                                                                                                        && m == 0 as ::core::ffi::c_int
                                                                                                    {
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"%4d %3s %s %s\0" as *const u8
                                                                                                                as *const ::core::ffi::c_char,
                                                                                                            Gc_AN,
                                                                                                            *CGlobals::SpeName.offset(wan1 as isize),
                                                                                                            Name_Multiple[mul as usize],
                                                                                                            Name_Angular[l as usize][m as usize],
                                                                                                        );
                                                                                                    } else {
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"         %s %s\0" as *const u8
                                                                                                                as *const ::core::ffi::c_char,
                                                                                                            Name_Multiple[mul as usize],
                                                                                                            Name_Angular[l as usize][m as usize],
                                                                                                        );
                                                                                                    }
                                                                                                    'port_c_scope_19577: {
                                                                                                        j = 1 as ::core::ffi::c_int;
                                                                                                        while j <= num0 {
                                                                                                            'port_c_scope_19593: {
                                                                                                                j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                                                if (0 as ::core::ffi::c_int) < i1 && j1 <= MaxN {
                                                                                                                    'port_c_scope_19597: {
                                                                                                                        fprintf(
                                                                                                                            fp_EV,
                                                                                                                            b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                            *array0
                                                                                                                                .offset(
                                                                                                                                    ((j - 1 as ::core::ffi::c_int) * n
                                                                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                                                                ),
                                                                                                                        );
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            j += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    fprintf(
                                                                                                        fp_EV,
                                                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    );
                                                                                                    i1 += 1;
                                                                                                }
                                                                                                m += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    mul += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                            }
                                                            Gc_AN += 1;
                                                        }
                                                    }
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
                    free(ie3 as *mut ::core::ffi::c_void);
                    free(is3 as *mut ::core::ffi::c_void);
                    free(array0 as *mut ::core::ffi::c_void);
                    if myid0 == Host_ID {
                        'port_c_scope_19475: {
                            fclose(fp_EV);
                        }
                    }
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11050: {
            Save_DOS_Col(
                n,
                MaxN,
                myid1,
                is2,
                ie2,
                MP,
                nh,
                CntOLP,
                EVec1,
                ko,
                NPROCS_WD1,
                Comm_World_StartID1,
            );
        }
    } else if strcasecmp(
        mode,
        b"lcaoout\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11053: {
            Save_LCAO_Col(
                n,
                MaxN,
                myid1,
                is2,
                ie2,
                MP,
                CntOLP,
                EVec1,
                ko,
                NPROCS_WD1,
                Comm_World_StartID1,
            );
        }
    } else if strcasecmp(mode, b"xanes\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11056: {
            Calc_XANES_Col(
                n,
                MaxN,
                myid1,
                ko,
                nh,
                CntOLP,
                CDM,
                EDM,
                Eele0,
                Eele1,
                myworld1,
                NPROCS_ID1,
                Comm_World1,
                NPROCS_WD1,
                Comm_World_StartID1,
                MPI_CommWD1,
                MP,
                is2,
                ie2,
                Ss,
                Cs,
                Hs,
                CDM1,
                EDM1,
                PDM1,
                size_H1,
                SP_NZeros,
                SP_Atoms,
                EVec1,
                Work1,
            );
        }
    } else if strcasecmp(mode, b"diag\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11059: {}
    }
    free(EVec_Rcv as *mut ::core::ffi::c_void);
    free(index_Rcv_j as *mut ::core::ffi::c_void);
    free(index_Rcv_i as *mut ::core::ffi::c_void);
    free(EVec_Snd as *mut ::core::ffi::c_void);
    free(index_Snd_j as *mut ::core::ffi::c_void);
    free(index_Snd_i as *mut ::core::ffi::c_void);
    free(Num_Rcv_EV as *mut ::core::ffi::c_void);
    free(Num_Snd_EV as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Calc_DM_Cluster_collinear(
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut FermiF2: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut diffF: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-13f64;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut FF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dFF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TmpEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    dtime(&raw mut stime);
    kmin = *is2.offset(myid1 as isize);
    kmax = *ie2.offset(myid1 as isize);
    FF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    dFF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    TmpEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_23474: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_25844: {
                let fresh18 = &raw mut *TmpEVec0.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    TmpEVec1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_23476: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_25793: {
                let fresh19 = &raw mut *TmpEVec1.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    spin = myworld1;
    loop {
        'port_c_scope_24546: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                'port_c_scope_24550: {
                    *DM1.offset(i as isize) = 0.0f64;
                    *EDM1.offset(i as isize) = 0.0f64;
                    if CGlobals::cal_partial_charge != 0 {
                        'port_c_scope_24555: {
                            *PDM1.offset(i as isize) = 0.0f64;
                        }
                    }
                }
                i += 1;
            }
        }
        po = 0 as ::core::ffi::c_int;
        'port_c_scope_23480: {
            k = *is2.offset(myid1 as isize);
            while k <= *ie2.offset(myid1 as isize) {
                'port_c_scope_25529: {
                    if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                        x = (*(*ko.offset(spin as isize)).offset(k as isize)
                            - CGlobals::ChemP_XANES[spin as usize])
                            * CGlobals::Beta;
                    } else {
                        x = (*(*ko.offset(spin as isize)).offset(k as isize) - CGlobals::ChemP)
                            * CGlobals::Beta;
                    }
                    if x <= -max_x {
                        x = -max_x;
                    }
                    if max_x <= x {
                        x = max_x;
                    }
                    FermiF = port_FermiFunc_scalar(x, spin, k, &raw mut po, &raw mut x);
                    *FF.offset(k as isize) = FermiF;
                    if CGlobals::cal_partial_charge != 0 {
                        'port_c_scope_25537: {
                            if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
                                x2 = (*(*ko.offset(spin as isize)).offset(k as isize)
                                    - (CGlobals::ChemP_XANES[spin as usize]
                                        + CGlobals::ene_win_partial_charge))
                                    * CGlobals::Beta;
                            } else {
                                x2 = (*(*ko.offset(spin as isize)).offset(k as isize)
                                    - (CGlobals::ChemP + CGlobals::ene_win_partial_charge))
                                    * CGlobals::Beta;
                            }
                            if x2 <= -max_x {
                                x2 = -max_x;
                            }
                            if max_x <= x2 {
                                x2 = max_x;
                            }
                            FermiF2 = port_FermiFunc_scalar(x2, spin, k, &raw mut po, &raw mut x);
                            diffF = fabs(FermiF - FermiF2);
                            *dFF.offset(k as isize) = diffF;
                        }
                    }
                }
                k += 1;
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_23482: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_25049: {
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    'port_c_scope_25053: {
                        i = 0 as ::core::ffi::c_int;
                        while i < tnoA {
                            'port_c_scope_25405: {
                                i0 = (Anum + i - 1 as ::core::ffi::c_int)
                                    * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                        + 1 as ::core::ffi::c_int)
                                    - *is2.offset(myid1 as isize);
                                'port_c_scope_25407: {
                                    k = kmin;
                                    while k <= kmax {
                                        'port_c_scope_25411: {
                                            *(*TmpEVec0.offset(i as isize))
                                                .offset((k - kmin) as isize) = *(*EVec1
                                                .offset(spin as isize))
                                            .offset((i0 + k) as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_25054: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_25058: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                'port_c_scope_25063: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < tnoB {
                                        'port_c_scope_25268: {
                                            j0 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                * (*ie2.offset(myid1 as isize)
                                                    - *is2.offset(myid1 as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                - *is2.offset(myid1 as isize);
                                            'port_c_scope_25270: {
                                                k = kmin;
                                                while k <= kmax {
                                                    'port_c_scope_25274: {
                                                        *(*TmpEVec1.offset(j as isize))
                                                            .offset((k - kmin) as isize) =
                                                            *(*EVec1.offset(spin as isize))
                                                                .offset((j0 + k) as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                'port_c_scope_25064: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tnoA {
                                        'port_c_scope_25068: {
                                            'port_c_scope_25069: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < tnoB {
                                                    'port_c_scope_25073: {
                                                        sum1 = 0.0f64;
                                                        sum2 = 0.0f64;
                                                        'port_c_scope_25076: {
                                                            k = kmin;
                                                            while k <= kmax {
                                                                'port_c_scope_25174: {
                                                                    dum = *FF.offset(k as isize)
                                                                        * *(*TmpEVec0
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        )
                                                                        * *(*TmpEVec1
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        );
                                                                    sum1 += dum;
                                                                    sum2 += dum
                                                                        * *(*ko
                                                                            .offset(spin as isize))
                                                                        .offset(k as isize);
                                                                }
                                                                k += 1;
                                                            }
                                                        }
                                                        *DM1.offset(p as isize) = sum1;
                                                        *EDM1.offset(p as isize) = sum2;
                                                        if CGlobals::cal_partial_charge != 0 {
                                                            'port_c_scope_25084: {
                                                                sum1 = 0.0f64;
                                                                'port_c_scope_25086: {
                                                                    k = kmin;
                                                                    while k <= kmax {
                                                                        'port_c_scope_25100: {
                                                                            sum1 += *dFF
                                                                                .offset(k as isize)
                                                                                * *(*TmpEVec0
                                                                                    .offset(
                                                                                        i as isize,
                                                                                    ))
                                                                                .offset(
                                                                                    (k - kmin)
                                                                                        as isize,
                                                                                )
                                                                                * *(*TmpEVec1
                                                                                    .offset(
                                                                                        j as isize,
                                                                                    ))
                                                                                .offset(
                                                                                    (k - kmin)
                                                                                        as isize,
                                                                                );
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                *PDM1.offset(p as isize) = sum1;
                                                            }
                                                        }
                                                        p += 1;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            LB_AN += 1;
                        }
                    }
                }
                GA_AN += 1;
            }
        }
        MPI_Allreduce(
            DM1 as *const ::core::ffi::c_void,
            Work1 as *mut ::core::ffi::c_void,
            size_H1,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        'port_c_scope_23484: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                *DM1.offset(i as isize) = *Work1.offset(i as isize);
                i += 1;
            }
        }
        MPI_Allreduce(
            EDM1 as *const ::core::ffi::c_void,
            Work1 as *mut ::core::ffi::c_void,
            size_H1,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        'port_c_scope_23486: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                *EDM1.offset(i as isize) = *Work1.offset(i as isize);
                i += 1;
            }
        }
        if CGlobals::cal_partial_charge != 0 {
            'port_c_scope_24877: {
                MPI_Allreduce(
                    PDM1 as *const ::core::ffi::c_void,
                    Work1 as *mut ::core::ffi::c_void,
                    size_H1,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    *MPI_CommWD1.offset(myworld1 as isize),
                );
                'port_c_scope_24879: {
                    i = 0 as ::core::ffi::c_int;
                    while i < size_H1 {
                        *PDM1.offset(i as isize) = *Work1.offset(i as isize);
                        i += 1;
                    }
                }
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_23489: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_24605: {
                    MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    ID = *CGlobals::G2ID.offset(GA_AN as isize);
                    'port_c_scope_24611: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_24615: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                if myid0 == ID {
                                    'port_c_scope_24622: {
                                        'port_c_scope_24653: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_24657: {
                                                    'port_c_scope_24658: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_24662: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *DM1.offset(p as isize);
                                                                *(*(*(*(*EDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *EDM1.offset(p as isize);
                                                                if CGlobals::cal_partial_charge != 0
                                                                {
                                                                    'port_c_scope_24670: {
                                                                        *(*(*(*(*CGlobals::Partial_DM.offset(spin as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(LB_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *PDM1.offset(p as isize);
                                                                    }
                                                                }
                                                                p += 1;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_24623: {
                                        'port_c_scope_24624: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_24628: {
                                                    'port_c_scope_24629: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_24633: {
                                                                p += 1;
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
                            LB_AN += 1;
                        }
                    }
                }
                GA_AN += 1;
            }
        }
        if !(CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 != 1 as ::core::ffi::c_int {
        'port_c_scope_23597: {
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24502: {
                    MPI_Isend(
                        DM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24467: {
                    MPI_Isend(
                        DM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24424: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24381: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            MPI_Bcast(
                Work1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_23603: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *DM1.offset(i as isize) = *Work1.offset(i as isize);
                    i += 1;
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24300: {
                    MPI_Isend(
                        EDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24265: {
                    MPI_Isend(
                        EDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24222: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_24179: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            MPI_Bcast(
                Work1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_23609: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *EDM1.offset(i as isize) = *Work1.offset(i as isize);
                    i += 1;
                }
            }
            if CGlobals::cal_partial_charge != 0 {
                'port_c_scope_23920: {
                    if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                        'port_c_scope_24097: {
                            MPI_Isend(
                                PDM1 as *const ::core::ffi::c_void,
                                size_H1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                                10 as ::core::ffi::c_int,
                                CGlobals::mpi_comm_level1,
                                &raw mut request,
                            );
                        }
                    }
                    if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                        'port_c_scope_24062: {
                            MPI_Isend(
                                PDM1 as *const ::core::ffi::c_void,
                                size_H1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                                20 as ::core::ffi::c_int,
                                CGlobals::mpi_comm_level1,
                                &raw mut request,
                            );
                        }
                    }
                    if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                        'port_c_scope_24019: {
                            MPI_Recv(
                                Work1 as *mut ::core::ffi::c_void,
                                size_H1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                                10 as ::core::ffi::c_int,
                                CGlobals::mpi_comm_level1,
                                &raw mut stat,
                            );
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                        'port_c_scope_23974: {
                            MPI_Recv(
                                Work1 as *mut ::core::ffi::c_void,
                                size_H1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                                20 as ::core::ffi::c_int,
                                CGlobals::mpi_comm_level1,
                                &raw mut stat,
                            );
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    MPI_Bcast(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        0 as ::core::ffi::c_int,
                        *MPI_CommWD1.offset(myworld1 as isize),
                    );
                    'port_c_scope_23926: {
                        i = 0 as ::core::ffi::c_int;
                        while i < size_H1 {
                            *PDM1.offset(i as isize) = *Work1.offset(i as isize);
                            i += 1;
                        }
                    }
                }
            }
            if myworld1 == 0 as ::core::ffi::c_int {
                spin = 1 as ::core::ffi::c_int;
            } else if myworld1 == 1 as ::core::ffi::c_int {
                spin = 0 as ::core::ffi::c_int;
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_23613: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_23617: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_23623: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_23627: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_23634: {
                                            'port_c_scope_23669: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_23673: {
                                                        'port_c_scope_23674: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_23678: {
                                                                    *(*(*(*(*CDM.offset(
                                                                        spin as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *DM1.offset(p as isize);
                                                                    *(*(*(*(*EDM.offset(
                                                                        spin as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *EDM1.offset(p as isize);
                                                                    if CGlobals::cal_partial_charge
                                                                        != 0
                                                                    {
                                                                        'port_c_scope_23686: {
                                                                            *(*(*(*(*CGlobals::Partial_DM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) = *PDM1.offset(p as isize);
                                                                        }
                                                                    }
                                                                    p += 1;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_23635: {
                                            'port_c_scope_23636: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_23640: {
                                                        'port_c_scope_23641: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_23645: {
                                                                    p += 1;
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
                                LB_AN += 1;
                            }
                        }
                    }
                    GA_AN += 1;
                }
            }
        }
    }
    free(dFF as *mut ::core::ffi::c_void);
    free(FF as *mut ::core::ffi::c_void);
    'port_c_scope_23493: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_23556: {
                free(*TmpEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_23495: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_23522: {
                free(*TmpEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Calc_ParDM_Cluster_collinear(
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut ParDM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e1: ::core::ffi::c_double = 0.;
    let mut b0: ::core::ffi::c_double = 0.;
    let mut b1: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time: ::core::ffi::c_double = 0.;
    let mut lumos: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut windowF: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpEVec0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TmpEVec1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    dtime(&raw mut stime);
    kmin = *is2.offset(myid1 as isize);
    kmax = *ie2.offset(myid1 as isize);
    windowF = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    TmpEVec0 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21718: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_23286: {
                let fresh16 = &raw mut *TmpEVec0.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    TmpEVec1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21720: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_23235: {
                let fresh17 = &raw mut *TmpEVec1.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((kmax - kmin + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    spin = myworld1;
    loop {
        'port_c_scope_22302: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                'port_c_scope_22306: {
                    *ParDM1.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        po = 0 as ::core::ffi::c_int;
        'port_c_scope_21724: {
            k = *is2.offset(myid1 as isize);
            while k <= *ie2.offset(myid1 as isize) {
                'port_c_scope_23011: {
                    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
                        'port_c_scope_23014: {
                            let mut in0: ::core::ffi::c_double = 0.;
                            let mut in1: ::core::ffi::c_double = 0.;
                            let mut out0: ::core::ffi::c_double = 0.;
                            let mut out1: ::core::ffi::c_double = 0.;
                            out0 = CGlobals::CWF_disentangling_Erange
                                [0 as ::core::ffi::c_int as usize];
                            in0 = CGlobals::CWF_disentangling_Erange
                                [1 as ::core::ffi::c_int as usize];
                            in1 = CGlobals::CWF_disentangling_Erange
                                [2 as ::core::ffi::c_int as usize];
                            out1 = CGlobals::CWF_disentangling_Erange
                                [3 as ::core::ffi::c_int as usize];
                            e = *(*ko.offset(spin as isize)).offset(k as isize);
                            *windowF.offset(k as isize) =
                                weight_CWF2(e, CGlobals::ChemP, in0, in1, out0, out1);
                        }
                    } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_23017: {
                            e = *(*ko.offset(spin as isize)).offset(k as isize);
                            b0 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT0;
                            b1 = 1.0f64 / CGlobals::CWF_disentangling_smearing_kBT1;
                            e0 = CGlobals::CWF_disentangling_Erange
                                [0 as ::core::ffi::c_int as usize]
                                + CGlobals::ChemP;
                            e1 = CGlobals::CWF_disentangling_Erange
                                [1 as ::core::ffi::c_int as usize]
                                + CGlobals::ChemP;
                            *windowF.offset(k as isize) = 1.0f64 / (exp(b0 * (e0 - e)) + 1.0f64)
                                * (1.0f64 / (exp(b1 * (e - e1)) + 1.0f64))
                                + CGlobals::CWF_disentangling_smearing_bound;
                        }
                    }
                }
                k += 1;
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_21726: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_22608: {
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    'port_c_scope_22612: {
                        i = 0 as ::core::ffi::c_int;
                        while i < tnoA {
                            'port_c_scope_22887: {
                                i0 = (Anum + i - 1 as ::core::ffi::c_int)
                                    * (*ie2.offset(myid1 as isize) - *is2.offset(myid1 as isize)
                                        + 1 as ::core::ffi::c_int)
                                    - *is2.offset(myid1 as isize);
                                'port_c_scope_22889: {
                                    k = kmin;
                                    while k <= kmax {
                                        'port_c_scope_22893: {
                                            *(*TmpEVec0.offset(i as isize))
                                                .offset((k - kmin) as isize) = *(*EVec1
                                                .offset(spin as isize))
                                            .offset((i0 + k) as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_22613: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_22617: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                'port_c_scope_22622: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < tnoB {
                                        'port_c_scope_22750: {
                                            j0 = (Bnum + j - 1 as ::core::ffi::c_int)
                                                * (*ie2.offset(myid1 as isize)
                                                    - *is2.offset(myid1 as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                - *is2.offset(myid1 as isize);
                                            'port_c_scope_22752: {
                                                k = kmin;
                                                while k <= kmax {
                                                    'port_c_scope_22756: {
                                                        *(*TmpEVec1.offset(j as isize))
                                                            .offset((k - kmin) as isize) =
                                                            *(*EVec1.offset(spin as isize))
                                                                .offset((j0 + k) as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                'port_c_scope_22623: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tnoA {
                                        'port_c_scope_22627: {
                                            'port_c_scope_22628: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < tnoB {
                                                    'port_c_scope_22632: {
                                                        sum1 = 0.0f64;
                                                        sum2 = 0.0f64;
                                                        'port_c_scope_22635: {
                                                            k = kmin;
                                                            while k <= kmax {
                                                                'port_c_scope_22652: {
                                                                    dum = *windowF
                                                                        .offset(k as isize)
                                                                        * *(*TmpEVec0
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        )
                                                                        * *(*TmpEVec1
                                                                            .offset(j as isize))
                                                                        .offset(
                                                                            (k - kmin) as isize,
                                                                        );
                                                                    sum1 += dum;
                                                                    sum2 += dum
                                                                        * *(*ko
                                                                            .offset(spin as isize))
                                                                        .offset(k as isize);
                                                                }
                                                                k += 1;
                                                            }
                                                        }
                                                        *ParDM1.offset(p as isize) = sum1;
                                                        p += 1;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            LB_AN += 1;
                        }
                    }
                }
                GA_AN += 1;
            }
        }
        MPI_Allreduce(
            ParDM1 as *const ::core::ffi::c_void,
            Work1 as *mut ::core::ffi::c_void,
            size_H1,
            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
            &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
            *MPI_CommWD1.offset(myworld1 as isize),
        );
        'port_c_scope_21728: {
            i = 0 as ::core::ffi::c_int;
            while i < size_H1 {
                *ParDM1.offset(i as isize) = *Work1.offset(i as isize);
                i += 1;
            }
        }
        p = 0 as ::core::ffi::c_int;
        'port_c_scope_21730: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= CGlobals::atomnum {
                'port_c_scope_22341: {
                    MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    Anum = *MP.offset(GA_AN as isize);
                    ID = *CGlobals::G2ID.offset(GA_AN as isize);
                    'port_c_scope_22347: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                            'port_c_scope_22351: {
                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                    .offset(LB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                Bnum = *MP.offset(GB_AN as isize);
                                if myid0 == ID {
                                    'port_c_scope_22358: {
                                        'port_c_scope_22389: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_22393: {
                                                    'port_c_scope_22394: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_22398: {
                                                                *(*(*(*(*ParDM
                                                                    .offset(spin as isize))
                                                                .offset(MA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *ParDM1.offset(p as isize);
                                                                p += 1;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_22359: {
                                        'port_c_scope_22360: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_22364: {
                                                    'port_c_scope_22365: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_22369: {
                                                                p += 1;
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
                            LB_AN += 1;
                        }
                    }
                }
                GA_AN += 1;
            }
        }
        if !(CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            && numprocs0 == 1 as ::core::ffi::c_int
            && spin == 0 as ::core::ffi::c_int)
        {
            break;
        }
        spin += 1;
    }
    if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int && numprocs0 != 1 as ::core::ffi::c_int {
        'port_c_scope_21830: {
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_22258: {
                    MPI_Isend(
                        ParDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_22222: {
                    MPI_Isend(
                        ParDM1 as *const ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut request,
                    );
                }
            }
            if *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_22179: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize),
                        10 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            if *Comm_World_StartID1.offset(0 as ::core::ffi::c_int as isize) == myid0 {
                'port_c_scope_22132: {
                    MPI_Recv(
                        Work1 as *mut ::core::ffi::c_void,
                        size_H1,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        *Comm_World_StartID1.offset(1 as ::core::ffi::c_int as isize),
                        20 as ::core::ffi::c_int,
                        CGlobals::mpi_comm_level1,
                        &raw mut stat,
                    );
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            MPI_Bcast(
                Work1 as *mut ::core::ffi::c_void,
                size_H1,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *MPI_CommWD1.offset(myworld1 as isize),
            );
            'port_c_scope_21836: {
                i = 0 as ::core::ffi::c_int;
                while i < size_H1 {
                    *ParDM1.offset(i as isize) = *Work1.offset(i as isize);
                    i += 1;
                }
            }
            if myworld1 == 0 as ::core::ffi::c_int {
                spin = 1 as ::core::ffi::c_int;
            } else if myworld1 == 1 as ::core::ffi::c_int {
                spin = 0 as ::core::ffi::c_int;
            }
            p = 0 as ::core::ffi::c_int;
            'port_c_scope_21839: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_21843: {
                        MA_AN = *CGlobals::F_G2M.offset(GA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        ID = *CGlobals::G2ID.offset(GA_AN as isize);
                        'port_c_scope_21849: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_21853: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    if myid0 == ID {
                                        'port_c_scope_21860: {
                                            'port_c_scope_21895: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_21899: {
                                                        'port_c_scope_21900: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_21904: {
                                                                    *(*(*(*(*ParDM.offset(
                                                                        spin as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *ParDM1.offset(p as isize);
                                                                    p += 1;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_21861: {
                                            'port_c_scope_21862: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_21866: {
                                                        'port_c_scope_21867: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_21871: {
                                                                    p += 1;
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
                                LB_AN += 1;
                            }
                        }
                    }
                    GA_AN += 1;
                }
            }
        }
    }
    free(windowF as *mut ::core::ffi::c_void);
    'port_c_scope_21733: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_21796: {
                free(*TmpEVec0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec0 as *mut ::core::ffi::c_void);
    'port_c_scope_21735: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_21762: {
                free(*TmpEVec1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(TmpEVec1 as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Save_DOS_Col(
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_cohp: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_cohp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut array0: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut SD: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut COHP: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut COOP: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs3: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_float;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SD = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_19161: {
            COHP = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_19163: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::COHP_num_pairs {
                    'port_c_scope_19250: {
                        let fresh12 = &raw mut *COHP.offset(i as isize);
                        *fresh12 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_19252: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_19256: {
                                    let fresh13 =
                                        &raw mut *(*COHP.offset(i as isize)).offset(j as isize);
                                    *fresh13 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            COOP = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_19165: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::COHP_num_pairs {
                    'port_c_scope_19169: {
                        let fresh14 = &raw mut *COOP.offset(i as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_19171: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_19175: {
                                    let fresh15 =
                                        &raw mut *(*COOP.offset(i as isize)).offset(j as isize);
                                    *fresh15 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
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
    if myid == Host_ID {
        'port_c_scope_19010: {
            strcpy(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b".Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_eig as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_19116: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
            strcpy(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b".Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_19073: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            }
            strcpy(
                &raw mut file_cohp as *mut ::core::ffi::c_char,
                b".cohp\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_cohp as *mut ::core::ffi::c_char,
            );
            fp_cohp = fopen(
                &raw mut file_cohp as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_cohp.is_null() {
                'port_c_scope_19021: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_cohp as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    iemin = n;
    'port_c_scope_16592: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_18943: {
                'port_c_scope_18944: {
                    i = 1 as ::core::ffi::c_int;
                    while i < n {
                        if CGlobals::ChemP + CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize]
                            < *(*ko.offset(spin as isize)).offset(i as isize)
                            && (i - 1 as ::core::ffi::c_int) < iemin
                        {
                            iemin = i - 1 as ::core::ffi::c_int;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if iemin < 1 as ::core::ffi::c_int {
        iemin = 1 as ::core::ffi::c_int;
    }
    iemax = 1 as ::core::ffi::c_int;
    'port_c_scope_16595: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_18872: {
                'port_c_scope_18873: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        if CGlobals::ChemP + CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize]
                            < *(*ko.offset(spin as isize)).offset(i as isize)
                        {
                            if iemax < i {
                                iemax = i;
                            }
                            break;
                        } else {
                            i += 1;
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if iemax == 1 as ::core::ffi::c_int {
        iemax = MaxN;
    }
    if MaxN < iemax {
        iemax = MaxN;
    }
    if myid == Host_ID && CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_18731: {
            fwrite(
                &raw mut CGlobals::Solver as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fwrite(
                &raw mut CGlobals::SpinP_switch as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            i = 1 as ::core::ffi::c_int;
            fwrite(
                &raw mut i as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fwrite(
                &raw mut i as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fwrite(
                &raw mut i as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            i = iemax - iemin + 1 as ::core::ffi::c_int;
            fwrite(
                &raw mut i as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fwrite(
                &raw mut CGlobals::COHP_num_pairs as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fwrite(
                &raw mut CGlobals::ChemP as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp_cohp,
            );
        }
    }
    'port_c_scope_16599: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17193: {
                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                if numprocs3 <= MaxN {
                    'port_c_scope_18565: {
                        av_num = MaxN as ::core::ffi::c_double / numprocs3 as ::core::ffi::c_double;
                        'port_c_scope_18634: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs3 {
                                'port_c_scope_18656: {
                                    *is3.offset(ID as isize) = (av_num
                                        * ID as ::core::ffi::c_double)
                                        as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = (av_num
                                        * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                                        as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset((numprocs3 - 1 as ::core::ffi::c_int) as isize) = MaxN;
                    }
                } else {
                    'port_c_scope_18566: {
                        'port_c_scope_18567: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < MaxN {
                                'port_c_scope_18602: {
                                    *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_18568: {
                            ID = MaxN;
                            while ID < numprocs3 {
                                'port_c_scope_18572: {
                                    *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                'port_c_scope_17196: {
                    p = iemin;
                    while p <= iemax {
                        'port_c_scope_17200: {
                            if numprocs == 1 as ::core::ffi::c_int {
                                'port_c_scope_18333: {
                                    'port_c_scope_18493: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < n {
                                            'port_c_scope_18497: {
                                                m = k
                                                    * (*ie2.offset(myid1 as isize)
                                                        - *is2.offset(myid1 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    + p
                                                    - 1 as ::core::ffi::c_int;
                                                *array0.offset(k as isize) = *(*EVec1
                                                    .offset(spin as isize))
                                                .offset(m as isize)
                                                    as ::core::ffi::c_float;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_18334: {
                                    po = 0 as ::core::ffi::c_int;
                                    'port_c_scope_18336: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs3 {
                                            if *is3.offset(ID as isize) <= p
                                                && p <= *ie3.offset(ID as isize)
                                            {
                                                po = 1 as ::core::ffi::c_int;
                                                ID0 = ID;
                                                break;
                                            } else {
                                                ID += 1;
                                            }
                                        }
                                    }
                                    ID1 = *Comm_World_StartID1.offset(spin as isize) + ID0;
                                    if myid == ID1 {
                                        'port_c_scope_18363: {
                                            'port_c_scope_18364: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < n {
                                                    'port_c_scope_18368: {
                                                        m = k
                                                            * (*ie2.offset(myid1 as isize)
                                                                - *is2.offset(myid1 as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                            + p
                                                            - *is3.offset(ID0 as isize);
                                                        *array0.offset(k as isize) = *(*EVec1
                                                            .offset(spin as isize))
                                                        .offset(m as isize)
                                                            as ::core::ffi::c_float;
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                    MPI_Bcast(
                                        array0 as *mut ::core::ffi::c_void,
                                        n + 1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_float
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID1,
                                        CGlobals::mpi_comm_level1,
                                    );
                                }
                            }
                            'port_c_scope_17202: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                        * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                {
                                    *SD.offset(i as isize) = 0.0f32;
                                    i += 1;
                                }
                            }
                            if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_18221: {
                                    'port_c_scope_18222: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::COHP_num_pairs {
                                            'port_c_scope_18226: {
                                                'port_c_scope_18227: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_18231: {
                                                            'port_c_scope_18232: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < CGlobals::List_YOUSO[7
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                {
                                                                    'port_c_scope_18236: {
                                                                        *(*(*COHP
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            0.0f64;
                                                                        *(*(*COOP
                                                                            .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize) =
                                                                            0.0f64;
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
                            i_vec[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                            i_vec[1 as ::core::ffi::c_int as usize] =
                                i_vec[2 as ::core::ffi::c_int as usize];
                            i_vec[0 as ::core::ffi::c_int as usize] =
                                i_vec[1 as ::core::ffi::c_int as usize];
                            if myid == Host_ID {
                                fwrite(
                                    &raw mut i_vec as *mut ::core::ffi::c_int
                                        as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                    3 as size_t,
                                    fp_ev,
                                );
                            }
                            'port_c_scope_17206: {
                                MA_AN = 1 as ::core::ffi::c_int;
                                while MA_AN <= CGlobals::Matomnum {
                                    'port_c_scope_17749: {
                                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_17754: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_17758: {
                                                    'port_c_scope_17759: {
                                                        LB_AN = 0 as ::core::ffi::c_int;
                                                        while LB_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(GA_AN as isize)
                                                        {
                                                            'port_c_scope_17763: {
                                                                GB_AN = *(*CGlobals::natn
                                                                    .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(GB_AN as isize);
                                                                tnoB = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize);
                                                                Bnum = *MP.offset(GB_AN as isize);
                                                                'port_c_scope_17768: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_18030: {
                                                                            *SD.offset((Anum + i) as isize)
                                                                                += *array0
                                                                                    .offset((Anum - 1 as ::core::ffi::c_int + i) as isize)
                                                                                    * *array0
                                                                                        .offset((Bnum - 1 as ::core::ffi::c_int + j) as isize)
                                                                                    * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize) as ::core::ffi::c_float;
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                                if CGlobals::COHP_calc_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_17771: {
                                                                        RnB = *(*CGlobals::ncn
                                                                            .offset(
                                                                                GA_AN as isize,
                                                                            ))
                                                                        .offset(LB_AN as isize);
                                                                        l1 = *(*CGlobals::atv_ijk
                                                                            .offset(RnB as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        l2 = *(*CGlobals::atv_ijk
                                                                            .offset(RnB as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        l3 = *(*CGlobals::atv_ijk
                                                                            .offset(RnB as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        'port_c_scope_17776: {
                                                                            i3 = 0 as ::core::ffi::c_int;
                                                                            while i3
                                                                                < CGlobals::COHP_num_pairs
                                                                            {
                                                                                'port_c_scope_17780: {
                                                                                    if GA_AN == *CGlobals::COHP_AtomA.offset(i3 as isize)
                                                                                        && GB_AN == *CGlobals::COHP_AtomB.offset(i3 as isize)
                                                                                        && l1 == *CGlobals::COHP_CellB1.offset(i3 as isize)
                                                                                        && l2 == *CGlobals::COHP_CellB2.offset(i3 as isize)
                                                                                        && l3 == *CGlobals::COHP_CellB3.offset(i3 as isize)
                                                                                    {
                                                                                        'port_c_scope_17783: {
                                                                                            'port_c_scope_17784: {
                                                                                                j = 0 as ::core::ffi::c_int;
                                                                                                while j < tnoB {
                                                                                                    'port_c_scope_17788: {
                                                                                                        *(*(*COHP.offset(i3 as isize)).offset(i as isize))
                                                                                                            .offset(j as isize) = (*array0
                                                                                                            .offset((Anum - 1 as ::core::ffi::c_int + i) as isize)
                                                                                                            * *array0
                                                                                                                .offset((Bnum - 1 as ::core::ffi::c_int + j) as isize))
                                                                                                            as ::core::ffi::c_double
                                                                                                            * *(*(*(*(*nh.offset(spin as isize)).offset(MA_AN as isize))
                                                                                                                .offset(LB_AN as isize))
                                                                                                                .offset(i as isize))
                                                                                                                .offset(j as isize);
                                                                                                        *(*(*COOP.offset(i3 as isize)).offset(i as isize))
                                                                                                            .offset(j as isize) = (*array0
                                                                                                            .offset((Anum - 1 as ::core::ffi::c_int + i) as isize)
                                                                                                            * *array0
                                                                                                                .offset((Bnum - 1 as ::core::ffi::c_int + j) as isize))
                                                                                                            as ::core::ffi::c_double
                                                                                                            * *(*(*(*OLP0.offset(MA_AN as isize))
                                                                                                                .offset(LB_AN as isize))
                                                                                                                .offset(i as isize))
                                                                                                                .offset(j as isize);
                                                                                                    }
                                                                                                    j += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                                i3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            LB_AN += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    MA_AN += 1;
                                }
                            }
                            'port_c_scope_17207: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= n {
                                    *array0.offset(i as isize) = *SD.offset(i as isize);
                                    i += 1;
                                }
                            }
                            MPI_Reduce(
                                array0 as *const ::core::ffi::c_void,
                                SD as *mut ::core::ffi::c_void,
                                n + 1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_float as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void
                                    as MPI_Op,
                                Host_ID,
                                CGlobals::mpi_comm_level1,
                            );
                            if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
                                'port_c_scope_17571: {
                                    'port_c_scope_17572: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::COHP_num_pairs {
                                            'port_c_scope_17576: {
                                                'port_c_scope_17577: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_17581: {
                                                            MPI_Allreduce(
                                                                MPI_IN_PLACE,
                                                                (*(*COHP.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                CGlobals::List_YOUSO[7
                                                                    as ::core::ffi::c_int
                                                                    as usize],
                                                                &raw mut CGlobals::ompi_mpi_double
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Op,
                                                                CGlobals::mpi_comm_level1,
                                                            );
                                                            MPI_Allreduce(
                                                                MPI_IN_PLACE,
                                                                (*(*COOP.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *mut ::core::ffi::c_void,
                                                                CGlobals::List_YOUSO[7
                                                                    as ::core::ffi::c_int
                                                                    as usize],
                                                                &raw mut CGlobals::ompi_mpi_double
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                &raw mut CGlobals::ompi_mpi_op_sum
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Op,
                                                                CGlobals::mpi_comm_level1,
                                                            );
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
                            if myid == Host_ID {
                                'port_c_scope_17550: {
                                    fwrite(
                                        SD.offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_float
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                                        n as size_t,
                                        fp_ev,
                                    );
                                }
                            }
                            if myid == Host_ID
                                && CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_17213: {
                                    fwrite(
                                        &raw mut spin as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        1 as size_t,
                                        fp_cohp,
                                    );
                                    i_vec[0 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    i_vec[1 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    i_vec[2 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    fwrite(
                                        &raw mut i_vec as *mut ::core::ffi::c_int
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        3 as size_t,
                                        fp_cohp,
                                    );
                                    fwrite(
                                        (*ko.offset(spin as isize)).offset(p as isize)
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        1 as size_t,
                                        fp_cohp,
                                    );
                                    'port_c_scope_17220: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::COHP_num_pairs {
                                            'port_c_scope_17224: {
                                                GA_AN = *CGlobals::COHP_AtomA.offset(i as isize);
                                                GB_AN = *CGlobals::COHP_AtomB.offset(i as isize);
                                                wanA =
                                                    *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoA =
                                                    *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                l1 = *CGlobals::COHP_CellB1.offset(i as isize);
                                                l2 = *CGlobals::COHP_CellB2.offset(i as isize);
                                                l3 = *CGlobals::COHP_CellB3.offset(i as isize);
                                                fwrite(
                                                    &raw mut i as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut GA_AN as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut GB_AN as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut tnoA as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut tnoB as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut l1 as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut l2 as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                fwrite(
                                                    &raw mut l3 as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp_cohp,
                                                );
                                                'port_c_scope_17242: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoA {
                                                        'port_c_scope_17246: {
                                                            fwrite(
                                                                (*(*COHP.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *const ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tnoB as size_t,
                                                                fp_cohp,
                                                            );
                                                            fwrite(
                                                                (*(*COOP.offset(i as isize))
                                                                    .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_double
                                                                    as *const ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tnoB as size_t,
                                                                fp_cohp,
                                                            );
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
                        p += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_16805: {
            fprintf(
                fp_eig,
                b"mode        1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                n,
            );
            fprintf(
                fp_eig,
                b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpinP_switch,
            );
            fprintf(
                fp_eig,
                b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp_eig,
                b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
            );
            fprintf(
                fp_eig,
                b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            fprintf(
                fp_eig,
                b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16814: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_17087: {
                        fprintf(
                            fp_eig,
                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::WhatSpecies.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpeciesNum,
            );
            fprintf(
                fp_eig,
                b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16818: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_17036: {
                        fprintf(
                            fp_eig,
                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::Spe_Total_CNO.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            MaxL = Supported_MaxL;
            fprintf(
                fp_eig,
                b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                Supported_MaxL,
            );
            fprintf(
                fp_eig,
                b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16823: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_16956: {
                        'port_c_scope_16957: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_16969: {
                                    fprintf(
                                        fp_eig,
                                        b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*CGlobals::Spe_Num_CBasis.offset(i as isize))
                                            .offset(l as isize),
                                    );
                                }
                                l += 1;
                            }
                        }
                        fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ChemP,
            );
            fprintf(
                fp_eig,
                b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                iemin,
                iemax,
            );
            fprintf(
                fp_eig,
                b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_16828: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_16855: {
                        fprintf(
                            fp_eig,
                            b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                            0 as ::core::ffi::c_int,
                        );
                        'port_c_scope_16857: {
                            i = iemin;
                            while i <= iemax {
                                'port_c_scope_16869: {
                                    fprintf(
                                        fp_eig,
                                        b"%lf \0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*ko.offset(spin as isize)).offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    spin += 1;
                }
            }
            fprintf(
                fp_eig,
                b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b"write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if myid == Host_ID {
        'port_c_scope_16769: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
            if !fp_ev.is_null() {
                fclose(fp_ev);
            }
            if !fp_cohp.is_null() {
                fclose(fp_cohp);
            }
        }
    }
    if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16636: {
            'port_c_scope_16637: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::COHP_num_pairs {
                    'port_c_scope_16714: {
                        'port_c_scope_16715: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_16730: {
                                    free(*(*COHP.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*COHP.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(COHP as *mut ::core::ffi::c_void);
            'port_c_scope_16639: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::COHP_num_pairs {
                    'port_c_scope_16651: {
                        'port_c_scope_16652: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                'port_c_scope_16668: {
                                    free(*(*COOP.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*COOP.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(COOP as *mut ::core::ffi::c_void);
        }
    }
    free(SD as *mut ::core::ffi::c_void);
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Save_LCAO_Col(
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut HOMO: [::core::ffi::c_int; 2] = [0; 2];
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 60.0f64;
    let mut operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs3: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_16379: {
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"%s%s.lcao\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"ab\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp1.is_null() {
                'port_c_scope_16384: {
                    remove(&raw mut operate as *mut ::core::ffi::c_char);
                    fclose(fp1);
                    fp1 = fopen(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                }
            }
        }
    }
    iemin = 1 as ::core::ffi::c_int;
    iemax = MaxN;
    'port_c_scope_15713: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_16273: {
                'port_c_scope_16274: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= MaxN {
                        'port_c_scope_16278: {
                            x = (*(*ko.offset(spin as isize)).offset(i as isize) - CGlobals::ChemP)
                                * CGlobals::Beta;
                            if x <= -max_x {
                                x = -max_x;
                            }
                            if max_x <= x {
                                x = max_x;
                            }
                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                            if 0.5f64 < FermiF {
                                HOMO[spin as usize] = i;
                            }
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_16189: {
            fwrite(
                &raw mut n as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut MaxN as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                HOMO[1 as ::core::ffi::c_int as usize] = HOMO[0 as ::core::ffi::c_int as usize];
            }
            fwrite(
                &raw mut HOMO as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                2 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::SpinP_switch as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fwrite(
                &raw mut CGlobals::Utot as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
        }
    }
    'port_c_scope_15715: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_15760: {
                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                if numprocs3 <= MaxN {
                    'port_c_scope_16023: {
                        av_num = MaxN as ::core::ffi::c_double / numprocs3 as ::core::ffi::c_double;
                        'port_c_scope_16092: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs3 {
                                'port_c_scope_16114: {
                                    *is3.offset(ID as isize) = (av_num
                                        * ID as ::core::ffi::c_double)
                                        as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = (av_num
                                        * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                                        as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset((numprocs3 - 1 as ::core::ffi::c_int) as isize) = MaxN;
                    }
                } else {
                    'port_c_scope_16024: {
                        'port_c_scope_16025: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < MaxN {
                                'port_c_scope_16060: {
                                    *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_16026: {
                            ID = MaxN;
                            while ID < numprocs3 {
                                'port_c_scope_16030: {
                                    *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                'port_c_scope_15763: {
                    p = iemin;
                    while p <= iemax {
                        'port_c_scope_15767: {
                            if numprocs == 1 as ::core::ffi::c_int {
                                'port_c_scope_15790: {
                                    'port_c_scope_15950: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < n {
                                            'port_c_scope_15954: {
                                                m = k
                                                    * (*ie2.offset(myid1 as isize)
                                                        - *is2.offset(myid1 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    + p
                                                    - 1 as ::core::ffi::c_int;
                                                *array0.offset(k as isize) = *(*EVec1
                                                    .offset(spin as isize))
                                                .offset(m as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_15791: {
                                    po = 0 as ::core::ffi::c_int;
                                    'port_c_scope_15793: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs3 {
                                            if *is3.offset(ID as isize) <= p
                                                && p <= *ie3.offset(ID as isize)
                                            {
                                                po = 1 as ::core::ffi::c_int;
                                                ID0 = ID;
                                                break;
                                            } else {
                                                ID += 1;
                                            }
                                        }
                                    }
                                    ID1 = *Comm_World_StartID1.offset(spin as isize) + ID0;
                                    if myid == ID1 {
                                        'port_c_scope_15818: {
                                            'port_c_scope_15819: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < n {
                                                    'port_c_scope_15823: {
                                                        m = k
                                                            * (*ie2.offset(myid1 as isize)
                                                                - *is2.offset(myid1 as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                            + p
                                                            - *is3.offset(ID0 as isize);
                                                        *array0.offset(k as isize) = *(*EVec1
                                                            .offset(spin as isize))
                                                        .offset(m as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                    MPI_Bcast(
                                        array0 as *mut ::core::ffi::c_void,
                                        n,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID1,
                                        CGlobals::mpi_comm_level1,
                                    );
                                }
                            }
                            if myid == Host_ID {
                                'port_c_scope_15771: {
                                    fwrite(
                                        array0 as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        n as size_t,
                                        fp1,
                                    );
                                }
                            }
                        }
                        p += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_15742: {
            if !fp1.is_null() {
                fclose(fp1);
            }
        }
    }
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_XANES_Col(
    mut n: ::core::ffi::c_int,
    mut MaxN: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
    mut myworld1: ::core::ffi::c_int,
    mut NPROCS_ID1: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS_WD1: *mut ::core::ffi::c_int,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut MP: *mut ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut Ss: *mut ::core::ffi::c_double,
    mut Cs: *mut ::core::ffi::c_double,
    mut Hs: *mut ::core::ffi::c_double,
    mut CDM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut size_H1: ::core::ffi::c_int,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut u1: ::core::ffi::c_int = 0;
    let mut u2: ::core::ffi::c_int = 0;
    let mut o1: ::core::ffi::c_int = 0;
    let mut Num_Excited_States: ::core::ffi::c_int = 0;
    let mut Num_Occupied_States: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut spin0: ::core::ffi::c_int = 0;
    let mut spin1: ::core::ffi::c_int = 0;
    let mut spinstate: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut UMOmax: ::core::ffi::c_int = 0;
    let mut OMOmin: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut array0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut is3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs3: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut SpinP_switch1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut MaxN1: ::core::ffi::c_int = 0;
    let mut Utot1: ::core::ffi::c_double = 0.;
    let mut Utot2: ::core::ffi::c_double = 0.;
    let mut Utot3: ::core::ffi::c_double = 0.;
    let mut C1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut C2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Z: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Ax: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Ay: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Az: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Cluster_HOMO1: [::core::ffi::c_int; 2] = [0; 2];
    let mut Num_XANES_Out: ::core::ffi::c_int = 0;
    let mut ind2ind: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut XANES_Out: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut XANES_Res: [::core::ffi::c_double; 10] = [0.; 10];
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_15582: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"             Calculation of XANES spectrum              \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    is3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    C2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11206: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_15502: {
                let fresh0 = &raw mut *C2.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n as size_t)
                        .wrapping_mul(MaxN as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    iemin = 1 as ::core::ffi::c_int;
    iemax = MaxN;
    'port_c_scope_11209: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_15049: {
                numprocs3 = *NPROCS_WD1.offset(spin as isize);
                if numprocs3 <= MaxN {
                    'port_c_scope_15327: {
                        av_num = MaxN as ::core::ffi::c_double / numprocs3 as ::core::ffi::c_double;
                        'port_c_scope_15396: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs3 {
                                'port_c_scope_15418: {
                                    *is3.offset(ID as isize) = (av_num
                                        * ID as ::core::ffi::c_double)
                                        as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = (av_num
                                        * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                                        as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        *is3.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
                        *ie3.offset((numprocs3 - 1 as ::core::ffi::c_int) as isize) = MaxN;
                    }
                } else {
                    'port_c_scope_15328: {
                        'port_c_scope_15329: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < MaxN {
                                'port_c_scope_15364: {
                                    *is3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_15330: {
                            ID = MaxN;
                            while ID < numprocs3 {
                                'port_c_scope_15334: {
                                    *is3.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie3.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                'port_c_scope_15052: {
                    p = iemin;
                    while p <= iemax {
                        'port_c_scope_15056: {
                            if numprocs == 1 as ::core::ffi::c_int {
                                'port_c_scope_15100: {
                                    'port_c_scope_15256: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < n {
                                            'port_c_scope_15260: {
                                                m = k
                                                    * (*ie2.offset(myid1 as isize)
                                                        - *is2.offset(myid1 as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                    + p
                                                    - 1 as ::core::ffi::c_int;
                                                *array0.offset(k as isize) = *(*EVec1
                                                    .offset(spin as isize))
                                                .offset(m as isize);
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_15101: {
                                    po = 0 as ::core::ffi::c_int;
                                    'port_c_scope_15103: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs3 {
                                            if *is3.offset(ID as isize) <= p
                                                && p <= *ie3.offset(ID as isize)
                                            {
                                                po = 1 as ::core::ffi::c_int;
                                                ID0 = ID;
                                                break;
                                            } else {
                                                ID += 1;
                                            }
                                        }
                                    }
                                    ID1 = *Comm_World_StartID1.offset(spin as isize) + ID0;
                                    if myid == ID1 {
                                        'port_c_scope_15128: {
                                            'port_c_scope_15129: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < n {
                                                    'port_c_scope_15133: {
                                                        m = k
                                                            * (*ie2.offset(myid1 as isize)
                                                                - *is2.offset(myid1 as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                            + p
                                                            - *is3.offset(ID0 as isize);
                                                        *array0.offset(k as isize) = *(*EVec1
                                                            .offset(spin as isize))
                                                        .offset(m as isize);
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                    MPI_Bcast(
                                        array0 as *mut ::core::ffi::c_void,
                                        n,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID1,
                                        CGlobals::mpi_comm_level1,
                                    );
                                }
                            }
                            'port_c_scope_15058: {
                                k = 0 as ::core::ffi::c_int;
                                while k < n {
                                    'port_c_scope_15062: {
                                        *(*C2.offset(spin as isize))
                                            .offset(((p - iemin) * n + k) as isize) =
                                            *array0.offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        p += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    sprintf(
        &raw mut operate as *mut ::core::ffi::c_char,
        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::xanes_gs_file as *mut ::core::ffi::c_char,
    );
    fp1 = fopen(
        &raw mut operate as *mut ::core::ffi::c_char,
        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp1.is_null() {
        'port_c_scope_14841: {
            fread(
                &raw mut n1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut MaxN1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut Cluster_HOMO1 as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                2 as size_t,
                fp1,
            );
            fread(
                &raw mut SpinP_switch1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp1,
            );
            fread(
                &raw mut Utot1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp1,
            );
            C1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((SpinP_switch1 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_14875: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch1 {
                    'port_c_scope_14921: {
                        let fresh1 = &raw mut *C1.offset(spin as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(n1 as size_t)
                                .wrapping_mul(MaxN1 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            'port_c_scope_14876: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= SpinP_switch1 {
                    'port_c_scope_14886: {
                        fread(
                            *C1.offset(spin as isize) as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            (n1 * MaxN1) as size_t,
                            fp1,
                        );
                    }
                    spin += 1;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_14842: {
            if myid == Host_ID {
                printf(
                    b"Could not find the xanes.gs.file: %s\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut operate as *mut ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    OLPmo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11213: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_14590: {
                let fresh2 = &raw mut *OLPmo.offset(direction as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_14593: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_14597: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_14751: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_14752: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh3 = &raw mut *(*OLPmo.offset(direction as isize))
                                .offset(Mc_AN as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_14600: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_14604: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_14672: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_14673: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh4 = &raw mut *(*(*OLPmo
                                            .offset(direction as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh4 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_14607: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_14611: {
                                                    let fresh5 = &raw mut *(*(*(*OLPmo
                                                        .offset(direction as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh5 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    Calc_OLPmo(OLPmo);
    MP2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_11217: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_14523: {
                *MP2.offset(Gc_AN as isize) = p;
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                p += tno0;
            }
            Gc_AN += 1;
        }
    }
    if strcmp(
        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_14422: {
            if CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int {
                spinstate = 0 as ::core::ffi::c_int;
            } else {
                spinstate = 1 as ::core::ffi::c_int;
            }
        }
    } else if strcmp(
        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_14425: {
            if CGlobals::Core_Hole_J <= 3 as ::core::ffi::c_int {
                spinstate = 0 as ::core::ffi::c_int;
            } else {
                spinstate = 1 as ::core::ffi::c_int;
            }
        }
    } else if strcmp(
        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_14428: {
            if CGlobals::Core_Hole_J <= 5 as ::core::ffi::c_int {
                spinstate = 0 as ::core::ffi::c_int;
            } else {
                spinstate = 1 as ::core::ffi::c_int;
            }
        }
    } else if strcmp(
        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_14431: {
            if CGlobals::Core_Hole_J <= 7 as ::core::ffi::c_int {
                spinstate = 0 as ::core::ffi::c_int;
            } else {
                spinstate = 1 as ::core::ffi::c_int;
            }
        }
    }
    spin0 = spinstate;
    if spin0 == 0 as ::core::ffi::c_int {
        spin1 = 1 as ::core::ffi::c_int;
    } else {
        spin1 = 0 as ::core::ffi::c_int;
    }
    static mut xanes_single_flag: ::core::ffi::c_int = 0;
    static mut xanes_double0_flag: ::core::ffi::c_int = 0;
    static mut xanes_double1_flag: ::core::ffi::c_int = 0;
    xanes_single_flag = 1 as ::core::ffi::c_int;
    xanes_double0_flag = 0 as ::core::ffi::c_int;
    xanes_double1_flag = 0 as ::core::ffi::c_int;
    p = CGlobals::HOMO_XANES[spin0 as usize];
    UMOmax = p;
    'port_c_scope_11227: {
        k = p + 1 as ::core::ffi::c_int;
        while k <= MaxN {
            'port_c_scope_14340: {
                if *(*ko.offset(spin0 as isize)).offset(k as isize)
                    - *(*ko.offset(spin0 as isize)).offset(p as isize)
                    < CGlobals::xanes_energy_range
                {
                    UMOmax = k;
                }
            }
            k += 1;
        }
    }
    OMOmin = p - 1 as ::core::ffi::c_int;
    'port_c_scope_11229: {
        k = p - 1 as ::core::ffi::c_int;
        while 1 as ::core::ffi::c_int <= k {
            'port_c_scope_14289: {
                if *(*ko.offset(spin0 as isize)).offset(p as isize)
                    - *(*ko.offset(spin0 as isize)).offset(k as isize)
                    < CGlobals::xanes_energy_range
                {
                    OMOmin = k;
                }
            }
            k -= 1;
        }
    }
    p = CGlobals::HOMO_XANES[spin0 as usize];
    p1 = CGlobals::HOMO_XANES[spin1 as usize];
    Num_Excited_States = UMOmax - p;
    Num_Occupied_States = p - OMOmin;
    if xanes_single_flag == 1 as ::core::ffi::c_int {
        Num_XANES_Out = Num_Excited_States;
    }
    if xanes_double0_flag == 1 as ::core::ffi::c_int {
        Num_XANES_Out += Num_Excited_States
            * (Num_Excited_States - 1 as ::core::ffi::c_int)
            * Num_Occupied_States;
    }
    if xanes_double1_flag == 1 as ::core::ffi::c_int {
        Num_XANES_Out += Num_Excited_States * Num_Excited_States * Num_Occupied_States;
    }
    XANES_Out = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Num_XANES_Out as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11238: {
        i = 0 as ::core::ffi::c_int;
        while i < Num_XANES_Out {
            'port_c_scope_14174: {
                let fresh6 = &raw mut *XANES_Out.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(10 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Z = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11240: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14128: {
                let fresh7 = &raw mut *Z.offset(spin as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(UMOmax as size_t)
                        .wrapping_mul(UMOmax as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Ax = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11242: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14082: {
                let fresh8 = &raw mut *Ax.offset(spin as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(UMOmax as size_t)
                        .wrapping_mul(UMOmax as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Ay = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11244: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14036: {
                let fresh9 = &raw mut *Ay.offset(spin as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(UMOmax as size_t)
                        .wrapping_mul(UMOmax as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Az = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11246: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13990: {
                let fresh10 = &raw mut *Az.offset(spin as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(UMOmax as size_t)
                        .wrapping_mul(UMOmax as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    ind2ind = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_11248: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13948: {
                let fresh11 = &raw mut *ind2ind.offset(spin as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(UMOmax as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spin += 1;
        }
    }
    'port_c_scope_11249: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13352: {
                'port_c_scope_13353: {
                    ii = 0 as ::core::ffi::c_int;
                    while ii < UMOmax {
                        'port_c_scope_13517: {
                            'port_c_scope_13518: {
                                jj = 0 as ::core::ffi::c_int;
                                while jj < UMOmax {
                                    'port_c_scope_13522: {
                                        sum = 0.0f64;
                                        sumx = 0.0f64;
                                        sumy = 0.0f64;
                                        sumz = 0.0f64;
                                        'port_c_scope_13527: {
                                            Mc_AN = 1 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_13613: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    TNO1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    Anum = *MP2.offset(Gc_AN as isize);
                                                    'port_c_scope_13618: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_13622: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                TNO2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                Bnum = *MP2.offset(Gh_AN as isize);
                                                                'port_c_scope_13627: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < TNO1 {
                                                                        'port_c_scope_13631: {
                                                                            ia = Anum + i;
                                                                            'port_c_scope_13633: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < TNO2 {
                                                                                    'port_c_scope_13637: {
                                                                                        jb = Bnum
                                                                                            + j;
                                                                                        tmp = *(*C1.offset(spin as isize))
                                                                                            .offset((n * ii + ia) as isize)
                                                                                            * *(*C2.offset(spin as isize))
                                                                                                .offset((n * jj + jb) as isize);
                                                                                        sum
                                                                                            += tmp
                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize);
                                                                                        sumx
                                                                                            += tmp
                                                                                                * *(*(*(*(*OLPmo.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize);
                                                                                        sumy
                                                                                            += tmp
                                                                                                * *(*(*(*(*OLPmo.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize);
                                                                                        sumz
                                                                                            += tmp
                                                                                                * *(*(*(*(*OLPmo.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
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
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        *(*Z.offset(spin as isize))
                                            .offset((UMOmax * jj + ii) as isize) = sum;
                                        *(*Ax.offset(spin as isize))
                                            .offset((UMOmax * jj + ii) as isize) = sumx;
                                        *(*Ay.offset(spin as isize))
                                            .offset((UMOmax * jj + ii) as isize) = sumy;
                                        *(*Az.offset(spin as isize))
                                            .offset((UMOmax * jj + ii) as isize) = sumz;
                                    }
                                    jj += 1;
                                }
                            }
                        }
                        ii += 1;
                    }
                }
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Z.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    UMOmax * UMOmax,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Ax.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    UMOmax * UMOmax,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Ay.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    UMOmax * UMOmax,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                MPI_Allreduce(
                    MPI_IN_PLACE,
                    (*Az.offset(spin as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    UMOmax * UMOmax,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
            }
            spin += 1;
        }
    }
    if xanes_single_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12013: {
            'port_c_scope_12014: {
                i = 0 as ::core::ffi::c_int;
                while i < UMOmax {
                    'port_c_scope_13322: {
                        *(*ind2ind.offset(spin1 as isize)).offset(i as isize) = i;
                    }
                    i += 1;
                }
            }
            p = CGlobals::HOMO_XANES[spin0 as usize];
            Num_Excited_States = UMOmax - p;
            Utot2 = CGlobals::Utot;
            'port_c_scope_12018: {
                k = myid;
                while k < Num_Excited_States {
                    'port_c_scope_12022: {
                        if myid == Host_ID {
                            'port_c_scope_13264: {
                                printf(
                                    b"Calc... myid=%2d %4d/%4d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    myid,
                                    k + 1 as ::core::ffi::c_int,
                                    Num_Excited_States,
                                );
                                fflush(CGlobals::stdout);
                            }
                        }
                        'port_c_scope_12024: {
                            i = 0 as ::core::ffi::c_int;
                            while i < p - 1 as ::core::ffi::c_int {
                                'port_c_scope_13238: {
                                    *(*ind2ind.offset(spin0 as isize)).offset(i as isize) = i;
                                }
                                i += 1;
                            }
                        }
                        *(*ind2ind.offset(spin0 as isize))
                            .offset((p - 1 as ::core::ffi::c_int) as isize) =
                            p - 1 as ::core::ffi::c_int + k;
                        Utot3 = Utot2 + *(*ko.offset(spin0 as isize)).offset((p + k) as isize)
                            - *(*ko.offset(spin0 as isize)).offset(p as isize);
                        Calc_Oscillator_Strength(
                            n,
                            UMOmax,
                            &raw mut CGlobals::HOMO_XANES as *mut ::core::ffi::c_int,
                            MP2,
                            ind2ind,
                            C1,
                            C2,
                            Z,
                            Ax,
                            Ay,
                            Az,
                            Utot1,
                            Utot3,
                            &raw mut XANES_Res as *mut ::core::ffi::c_double,
                        );
                        *(*XANES_Out.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            XANES_Res[0 as ::core::ffi::c_int as usize];
                        *(*XANES_Out.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                            XANES_Res[1 as ::core::ffi::c_int as usize];
                        *(*XANES_Out.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                            XANES_Res[2 as ::core::ffi::c_int as usize];
                        *(*XANES_Out.offset(k as isize)).offset(3 as ::core::ffi::c_int as isize) =
                            XANES_Res[3 as ::core::ffi::c_int as usize];
                    }
                    k += numprocs;
                }
            }
        }
    }
    'port_c_scope_11251: {
        k = 0 as ::core::ffi::c_int;
        while k < Num_Excited_States {
            'port_c_scope_11961: {
                ID = k % numprocs;
                MPI_Bcast(
                    (*XANES_Out.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    5 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            k += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_11786: {
            sprintf(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"%s%s.xanes\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut file1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp1.is_null() {
                'port_c_scope_11790: {
                    setvbuf(
                        fp1,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp1,
                        b"# core.hole.state: atom=%3d  orbial=%2s index=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::Core_Hole_Atom,
                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                        CGlobals::Core_Hole_J,
                    );
                    fprintf(
                        fp1,
                        b"# #1:serial number #2:Excitation energy (eV) #4:Px #5:Py #6:Pz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(fp1, b"#\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_11795: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Num_XANES_Out {
                            'port_c_scope_11806: {
                                fprintf(
                                    fp1,
                                    b"%4d %15.12f %15.12f %15.12f %15.12f  # excited state=%4d (spin=%d)\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    i + 1 as ::core::ffi::c_int,
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*XANES_Out.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                    CGlobals::HOMO_XANES[spin0 as usize] + i,
                                    spin0,
                                );
                            }
                            i += 1;
                        }
                    }
                    fclose(fp1);
                }
            }
        }
    }
    'port_c_scope_11253: {
        i = 0 as ::core::ffi::c_int;
        while i < Num_XANES_Out {
            'port_c_scope_11764: {
                free(*XANES_Out.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(XANES_Out as *mut ::core::ffi::c_void);
    'port_c_scope_11255: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11734: {
                free(*Z.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Z as *mut ::core::ffi::c_void);
    'port_c_scope_11257: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11704: {
                free(*Ax.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Ax as *mut ::core::ffi::c_void);
    'port_c_scope_11259: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11674: {
                free(*Ay.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Ay as *mut ::core::ffi::c_void);
    'port_c_scope_11261: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11644: {
                free(*Az.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Az as *mut ::core::ffi::c_void);
    'port_c_scope_11263: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11614: {
                free(*ind2ind.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(ind2ind as *mut ::core::ffi::c_void);
    free(MP2 as *mut ::core::ffi::c_void);
    'port_c_scope_11266: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11577: {
                free(*C2.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(C2 as *mut ::core::ffi::c_void);
    'port_c_scope_11268: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch1 {
            'port_c_scope_11545: {
                free(*C1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(C1 as *mut ::core::ffi::c_void);
    free(array0 as *mut ::core::ffi::c_void);
    free(is3 as *mut ::core::ffi::c_void);
    free(ie3 as *mut ::core::ffi::c_void);
    'port_c_scope_11273: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_11293: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_11295: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_11311: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_11451: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_11452: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_11313: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_11333: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_11394: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_11395: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_11335: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_11359: {
                                                    free(
                                                        *(*(*(*OLPmo.offset(direction as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*OLPmo.offset(direction as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*OLPmo.offset(direction as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*OLPmo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(OLPmo as *mut ::core::ffi::c_void);
    OLPmo = ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
}
unsafe extern "C" fn Calc_Oscillator_Strength(
    mut n: ::core::ffi::c_int,
    mut UMOmax: ::core::ffi::c_int,
    mut Nocc: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut ind2ind: *mut *mut ::core::ffi::c_int,
    mut Z0: *mut *mut ::core::ffi::c_double,
    mut A: *mut *mut ::core::ffi::c_double,
    mut Z: *mut *mut ::core::ffi::c_double,
    mut Ax: *mut *mut ::core::ffi::c_double,
    mut Ay: *mut *mut ::core::ffi::c_double,
    mut Az: *mut *mut ::core::ffi::c_double,
    mut Utot1: ::core::ffi::c_double,
    mut Utot2: ::core::ffi::c_double,
    mut XANES_Res: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut det: [::core::ffi::c_double; 2] = [0.; 2];
    let mut alldet: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut allsum: ::core::ffi::c_double = 0.;
    let mut allsumx: ::core::ffi::c_double = 0.;
    let mut allsumy: ::core::ffi::c_double = 0.;
    let mut allsumz: ::core::ffi::c_double = 0.;
    let mut os: ::core::ffi::c_double = 0.;
    let mut osx: ::core::ffi::c_double = 0.;
    let mut osy: ::core::ffi::c_double = 0.;
    let mut osz: ::core::ffi::c_double = 0.;
    let mut p2: ::core::ffi::c_double = 0.;
    let mut px2: ::core::ffi::c_double = 0.;
    let mut py2: ::core::ffi::c_double = 0.;
    let mut pz2: ::core::ffi::c_double = 0.;
    let mut px: ::core::ffi::c_double = 0.;
    let mut py: ::core::ffi::c_double = 0.;
    let mut pz: ::core::ffi::c_double = 0.;
    let mut fsum: ::core::ffi::c_double = 0.;
    let mut fsumx: ::core::ffi::c_double = 0.;
    let mut fsumy: ::core::ffi::c_double = 0.;
    let mut fsumz: ::core::ffi::c_double = 0.;
    let mut sumx: ::core::ffi::c_double = 0.;
    let mut sumy: ::core::ffi::c_double = 0.;
    let mut sumz: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    dtime(&raw mut stime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_12154: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_13040: {
                'port_c_scope_13041: {
                    jj = 0 as ::core::ffi::c_int;
                    while jj < *Nocc.offset(spin as isize) {
                        'port_c_scope_13045: {
                            j = *(*ind2ind.offset(spin as isize)).offset(jj as isize);
                            'port_c_scope_13047: {
                                ii = 0 as ::core::ffi::c_int;
                                while ii < *Nocc.offset(spin as isize) {
                                    'port_c_scope_13051: {
                                        *(*Z0.offset(spin as isize)).offset(
                                            (*Nocc.offset(spin as isize) * jj + ii) as isize,
                                        ) = *(*Z.offset(spin as isize))
                                            .offset((UMOmax * j + ii) as isize);
                                    }
                                    ii += 1;
                                }
                            }
                        }
                        jj += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_12155: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12767: {
                det[spin as usize] =
                    Lapack_LU_Dinverse(*Nocc.offset(spin as isize), *Z0.offset(spin as isize));
            }
            spin += 1;
        }
    }
    alldet = det[0 as ::core::ffi::c_int as usize] * det[1 as ::core::ffi::c_int as usize];
    'port_c_scope_12157: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_12656: {
                'port_c_scope_12657: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Nocc.offset(spin as isize) {
                        'port_c_scope_12661: {
                            'port_c_scope_12662: {
                                j = 0 as ::core::ffi::c_int;
                                while j < *Nocc.offset(spin as isize) {
                                    'port_c_scope_12666: {
                                        tmp = *(*Z0.offset(spin as isize))
                                            .offset((*Nocc.offset(spin as isize) * j + i) as isize);
                                        *(*Z0.offset(spin as isize)).offset(
                                            (*Nocc.offset(spin as isize) * j + i) as isize,
                                        ) = tmp * alldet;
                                    }
                                    j += 1;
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
    'port_c_scope_12158: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_12237: {
                'port_c_scope_12238: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12399: {
                            'port_c_scope_12400: {
                                ii = 0 as ::core::ffi::c_int;
                                while ii < *Nocc.offset(spin as isize) {
                                    'port_c_scope_12404: {
                                        if k == 0 as ::core::ffi::c_int {
                                            'port_c_scope_12407: {
                                                'port_c_scope_12556: {
                                                    jj = 0 as ::core::ffi::c_int;
                                                    while jj < *Nocc.offset(spin as isize) {
                                                        'port_c_scope_12560: {
                                                            j = *(*ind2ind.offset(spin as isize))
                                                                .offset(jj as isize);
                                                            *(*A.offset(spin as isize)).offset(
                                                                (*Nocc.offset(spin as isize) * ii
                                                                    + jj)
                                                                    as isize,
                                                            ) = *(*Ax.offset(spin as isize))
                                                                .offset((UMOmax * j + ii) as isize);
                                                        }
                                                        jj += 1;
                                                    }
                                                }
                                            }
                                        } else if k == 1 as ::core::ffi::c_int {
                                            'port_c_scope_12410: {
                                                'port_c_scope_12486: {
                                                    jj = 0 as ::core::ffi::c_int;
                                                    while jj < *Nocc.offset(spin as isize) {
                                                        'port_c_scope_12490: {
                                                            j = *(*ind2ind.offset(spin as isize))
                                                                .offset(jj as isize);
                                                            *(*A.offset(spin as isize)).offset(
                                                                (*Nocc.offset(spin as isize) * ii
                                                                    + jj)
                                                                    as isize,
                                                            ) = *(*Ay.offset(spin as isize))
                                                                .offset((UMOmax * j + ii) as isize);
                                                        }
                                                        jj += 1;
                                                    }
                                                }
                                            }
                                        } else if k == 2 as ::core::ffi::c_int {
                                            'port_c_scope_12413: {
                                                'port_c_scope_12414: {
                                                    jj = 0 as ::core::ffi::c_int;
                                                    while jj < *Nocc.offset(spin as isize) {
                                                        'port_c_scope_12418: {
                                                            j = *(*ind2ind.offset(spin as isize))
                                                                .offset(jj as isize);
                                                            *(*A.offset(spin as isize)).offset(
                                                                (*Nocc.offset(spin as isize) * ii
                                                                    + jj)
                                                                    as isize,
                                                            ) = *(*Az.offset(spin as isize))
                                                                .offset((UMOmax * j + ii) as isize);
                                                        }
                                                        jj += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ii += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                fsum = 0.0f64;
                'port_c_scope_12240: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_12303: {
                            'port_c_scope_12304: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *Nocc.offset(spin as isize) {
                                    'port_c_scope_12308: {
                                        'port_c_scope_12309: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < *Nocc.offset(spin as isize) {
                                                'port_c_scope_12313: {
                                                    fsum += *(*A.offset(spin as isize)).offset(
                                                        (*Nocc.offset(spin as isize) * i + j)
                                                            as isize,
                                                    ) * *(*Z0.offset(spin as isize))
                                                        .offset(
                                                            (*Nocc.offset(spin as isize) * i + j)
                                                                as isize,
                                                        );
                                                }
                                                j += 1;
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
                if k == 0 as ::core::ffi::c_int {
                    'port_c_scope_12243: {
                        px = fsum;
                        px2 = fsum * fsum;
                    }
                } else if k == 1 as ::core::ffi::c_int {
                    'port_c_scope_12246: {
                        py = fsum;
                        py2 = fsum * fsum;
                    }
                } else if k == 2 as ::core::ffi::c_int {
                    'port_c_scope_12249: {
                        pz = fsum;
                        pz2 = fsum * fsum;
                    }
                }
            }
            k += 1;
        }
    }
    p2 = px2 + py2 + pz2;
    *XANES_Res.offset(0 as ::core::ffi::c_int as isize) = fabs(Utot1 - Utot2) * eV2Hartree;
    *XANES_Res.offset(1 as ::core::ffi::c_int as isize) = px;
    *XANES_Res.offset(2 as ::core::ffi::c_int as isize) = py;
    *XANES_Res.offset(3 as ::core::ffi::c_int as isize) = pz;
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Lapack_LU_Dinverse(
    mut n: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut thisprogram: *mut ::core::ffi::c_char = b"Lapack_LU_inverse\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut det: ::core::ffi::c_double = 0.;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    ipiv =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    dgetrf_(
        &raw mut n,
        &raw mut n,
        A,
        &raw mut n,
        ipiv as *mut INTEGER,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12974: {
            printf(
                b"dgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
        }
    }
    det = 1.0f64;
    'port_c_scope_12802: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_12935: {
                tmp = det;
                det = tmp * *A.offset((n * i + i) as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_12803: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_12903: {
                if *ipiv.offset(i as isize) != i + 1 as ::core::ffi::c_int {
                    'port_c_scope_12906: {
                        det = -det;
                    }
                }
            }
            i += 1;
        }
    }
    lwork = 4 as ::core::ffi::c_int * n;
    work = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(lwork as size_t),
    ) as *mut ::core::ffi::c_double;
    dgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv as *mut INTEGER,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12829: {
            printf(
                b"dgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
        }
    }
    free(work as *mut ::core::ffi::c_void);
    free(ipiv as *mut ::core::ffi::c_void);
    return det;
}
unsafe extern "C" fn Calc_KS_orbitals_on_grid_single(
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Nmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut orb: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut orb1: ::core::ffi::c_int = 0;
    let mut orb2: ::core::ffi::c_int = 0;
    let mut phi_on_grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut b_on_grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut work1_on_grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut work2_on_grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ev: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut asum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut proj_chi: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut stime1: ::core::ffi::c_double = 0.;
    let mut etime1: ::core::ffi::c_double = 0.;
    dtime(&raw mut stime);
    kmin = *is2.offset(myid1 as isize);
    kmax = *ie2.offset(myid1 as isize);
    spin = 0 as ::core::ffi::c_int;
    'port_c_scope_37113: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_40393: {
                *Work1.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    Nmax = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
    work1_on_grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    work2_on_grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    phi_on_grid = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_37118: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_40300: {
                let fresh20 = &raw mut *phi_on_grid.offset(i as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNumGrid as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_40302: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::TNumGrid {
                        'port_c_scope_40306: {
                            *(*phi_on_grid.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    b_on_grid = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_37120: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_40235: {
                let fresh21 = &raw mut *b_on_grid.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNumGrid as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_40237: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::TNumGrid {
                        'port_c_scope_40241: {
                            *(*b_on_grid.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut ::core::ffi::c_double;
    ev = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Nmax as size_t),
    ) as *mut ::core::ffi::c_double;
    asum = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    proj_chi = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_37125: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_39986: {
                'port_c_scope_39987: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n {
                        'port_c_scope_40121: {
                            i0 = i * (kmax - kmin + 1 as ::core::ffi::c_int)
                                + orb
                                + 1 as ::core::ffi::c_int
                                - kmin;
                            *Work1.offset(i as isize) =
                                *(*EVec1.offset(spin as isize)).offset(i0 as isize);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_39988: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_39992: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(Gc_AN as isize) - 1 as ::core::ffi::c_int;
                            'port_c_scope_39997: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_40001: {
                                        GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        'port_c_scope_40003: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_40007: {
                                                    *(*phi_on_grid.offset(orb as isize))
                                                        .offset(GN as isize) += *Work1
                                                        .offset((Anum + i) as isize)
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Nc += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            orb += 1;
        }
    }
    'port_c_scope_37724: {
        'port_c_scope_39832: {
            orb1 = 0 as ::core::ffi::c_int;
            while orb1 < Nmax {
                'port_c_scope_39836: {
                    'port_c_scope_39837: {
                        orb2 = 0 as ::core::ffi::c_int;
                        while orb2 < Nmax {
                            'port_c_scope_39841: {
                                'port_c_scope_39842: {
                                    GN = 0 as ::core::ffi::c_int;
                                    while GN < CGlobals::TNumGrid {
                                        'port_c_scope_39930: {
                                            *work1_on_grid.offset(GN as isize) = *(*phi_on_grid
                                                .offset(orb1 as isize))
                                            .offset(GN as isize)
                                                * *(*phi_on_grid.offset(orb2 as isize))
                                                    .offset(GN as isize);
                                        }
                                        GN += 1;
                                    }
                                }
                                Exchange_Poisson(work1_on_grid, work2_on_grid);
                                'port_c_scope_39846: {
                                    GN = 0 as ::core::ffi::c_int;
                                    while GN < CGlobals::TNumGrid {
                                        'port_c_scope_39850: {
                                            *(*b_on_grid.offset(orb1 as isize))
                                                .offset(GN as isize) -= *work2_on_grid
                                                .offset(GN as isize)
                                                * *(*phi_on_grid.offset(orb2 as isize))
                                                    .offset(GN as isize);
                                        }
                                        GN += 1;
                                    }
                                }
                            }
                            orb2 += 1;
                        }
                    }
                }
                orb1 += 1;
            }
        }
    }
    'port_c_scope_37127: {
        orb1 = 0 as ::core::ffi::c_int;
        while orb1 < Nmax {
            'port_c_scope_37641: {
                'port_c_scope_37642: {
                    orb2 = 0 as ::core::ffi::c_int;
                    while orb2 < Nmax {
                        'port_c_scope_37646: {
                            sum = 0.0f64;
                            'port_c_scope_37648: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_37671: {
                                        sum += *(*b_on_grid.offset(orb1 as isize))
                                            .offset(GN as isize)
                                            * *(*phi_on_grid.offset(orb2 as isize))
                                                .offset(GN as isize);
                                    }
                                    GN += 1;
                                }
                            }
                            *B.offset((orb1 * Nmax + orb2) as isize) = sum * CGlobals::GridVol;
                        }
                        orb2 += 1;
                    }
                }
            }
            orb1 += 1;
        }
    }
    Eigen_lapack3(B, ev, Nmax, Nmax);
    'port_c_scope_37129: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_37602: {
                printf(
                    b"VVV1 orb=%2d ev=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    orb,
                    *ev.offset(orb as isize),
                );
            }
            orb += 1;
        }
    }
    'port_c_scope_37130: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_37575: {
                *ev.offset(orb as isize) = 1.0f64 / *ev.offset(orb as isize);
            }
            orb += 1;
        }
    }
    'port_c_scope_37131: {
        orb1 = 0 as ::core::ffi::c_int;
        while orb1 < Nmax {
            'port_c_scope_37471: {
                'port_c_scope_37472: {
                    GN = 0 as ::core::ffi::c_int;
                    while GN < CGlobals::TNumGrid {
                        'port_c_scope_37543: {
                            *(*phi_on_grid.offset(orb1 as isize)).offset(GN as isize) = 0.0f64;
                        }
                        GN += 1;
                    }
                }
                'port_c_scope_37473: {
                    orb2 = 0 as ::core::ffi::c_int;
                    while orb2 < Nmax {
                        'port_c_scope_37477: {
                            tmp = *B.offset((orb1 * Nmax + orb2) as isize);
                            'port_c_scope_37479: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_37483: {
                                        *(*phi_on_grid.offset(orb1 as isize))
                                            .offset(GN as isize) +=
                                            *(*b_on_grid.offset(orb2 as isize)).offset(GN as isize)
                                                * tmp;
                                    }
                                    GN += 1;
                                }
                            }
                        }
                        orb2 += 1;
                    }
                }
            }
            orb1 += 1;
        }
    }
    'port_c_scope_37132: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_37265: {
                'port_c_scope_37266: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_37270: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(Gc_AN as isize) - 1 as ::core::ffi::c_int;
                            'port_c_scope_37275: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_37400: {
                                        *asum.offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_37276: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_37314: {
                                        GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        tmp = *(*phi_on_grid.offset(orb as isize))
                                            .offset(GN as isize);
                                        'port_c_scope_37317: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_37321: {
                                                    *asum.offset(i as isize) += tmp
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Nc += 1;
                                }
                            }
                            'port_c_scope_37277: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_37281: {
                                        *proj_chi.offset((Anum + i) as isize) =
                                            *asum.offset(i as isize) * CGlobals::GridVol;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            orb += 1;
        }
    }
    free(work1_on_grid as *mut ::core::ffi::c_void);
    free(work2_on_grid as *mut ::core::ffi::c_void);
    'port_c_scope_37135: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_37228: {
                free(*phi_on_grid.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(phi_on_grid as *mut ::core::ffi::c_void);
    'port_c_scope_37137: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_37196: {
                free(*b_on_grid.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b_on_grid as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(ev as *mut ::core::ffi::c_void);
    free(asum as *mut ::core::ffi::c_void);
    free(proj_chi as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Exchange_Poisson(
    mut work1_on_grid: *mut ::core::ffi::c_double,
    mut work2_on_grid: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut GN_in: ::core::ffi::c_int = 0;
    let mut GN_out: ::core::ffi::c_int = 0;
    let mut sk1: ::core::ffi::c_double = 0.;
    let mut sk2: ::core::ffi::c_double = 0.;
    let mut sk3: ::core::ffi::c_double = 0.;
    let mut fac_invG2: ::core::ffi::c_double = 0.;
    let mut Gx: ::core::ffi::c_double = 0.;
    let mut Gy: ::core::ffi::c_double = 0.;
    let mut Gz: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut ReTmp1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImTmp1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ReTmp2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ImTmp2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut r#in: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut out: *mut fftw_complex = ::core::ptr::null_mut::<fftw_complex>();
    let mut p: fftw_plan = ::core::ptr::null_mut::<fftw_plan_s>();
    dtime(&raw mut stime);
    ReTmp1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    ImTmp1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    ReTmp2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    ImTmp2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    r#in = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    out = fftw_malloc(
        (::core::mem::size_of::<fftw_complex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[17 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut fftw_complex;
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_37849: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid1 {
            'port_c_scope_39250: {
                'port_c_scope_39251: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Ngrid2 {
                        'port_c_scope_39255: {
                            GN_in = i * CGlobals::Ngrid2 * CGlobals::Ngrid3 + j * CGlobals::Ngrid3;
                            'port_c_scope_39257: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Ngrid3 {
                                    'port_c_scope_39332: {
                                        (*r#in.offset(k as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *work1_on_grid.offset((GN_in + k) as isize);
                                        (*r#in.offset(k as isize))
                                            [1 as ::core::ffi::c_int as usize] = 0.0f64;
                                    }
                                    k += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_39259: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Ngrid3 {
                                    'port_c_scope_39263: {
                                        GN_out = k * CGlobals::Ngrid1 * CGlobals::Ngrid2
                                            + i * CGlobals::Ngrid2
                                            + j;
                                        *ReTmp1.offset(GN_out as isize) = (*out.offset(k as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp1.offset(GN_out as isize) = (*out.offset(k as isize))
                                            [1 as ::core::ffi::c_int as usize];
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
    fftw_destroy_plan(p);
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid2,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_37852: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::Ngrid3 {
            'port_c_scope_39064: {
                'port_c_scope_39065: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid1 {
                        'port_c_scope_39069: {
                            GN_in = k * CGlobals::Ngrid1 * CGlobals::Ngrid2 + i * CGlobals::Ngrid2;
                            'port_c_scope_39071: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Ngrid2 {
                                    'port_c_scope_39146: {
                                        (*r#in.offset(j as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *ReTmp1.offset((GN_in + j) as isize);
                                        (*r#in.offset(j as isize))
                                            [1 as ::core::ffi::c_int as usize] =
                                            *ImTmp1.offset((GN_in + j) as isize);
                                    }
                                    j += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_39073: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Ngrid2 {
                                    'port_c_scope_39077: {
                                        GN_out = j * CGlobals::Ngrid3 * CGlobals::Ngrid1
                                            + k * CGlobals::Ngrid1
                                            + i;
                                        *ReTmp2.offset(GN_out as isize) = (*out.offset(j as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp2.offset(GN_out as isize) = (*out.offset(j as isize))
                                            [1 as ::core::ffi::c_int as usize];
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
    fftw_destroy_plan(p);
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid1,
        r#in,
        out,
        -(1 as ::core::ffi::c_int),
        FFTW_ESTIMATE,
    );
    'port_c_scope_37855: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::Ngrid2 {
            'port_c_scope_38878: {
                'port_c_scope_38879: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::Ngrid3 {
                        'port_c_scope_38883: {
                            GN_in = j * CGlobals::Ngrid3 * CGlobals::Ngrid1 + k * CGlobals::Ngrid1;
                            'port_c_scope_38885: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Ngrid1 {
                                    'port_c_scope_38960: {
                                        (*r#in.offset(i as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *ReTmp2.offset((GN_in + i) as isize);
                                        (*r#in.offset(i as isize))
                                            [1 as ::core::ffi::c_int as usize] =
                                            *ImTmp2.offset((GN_in + i) as isize);
                                    }
                                    i += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_38887: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Ngrid1 {
                                    'port_c_scope_38891: {
                                        GN_out = i * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                            + j * CGlobals::Ngrid3
                                            + k;
                                        *ReTmp1.offset(GN_out as isize) = (*out.offset(i as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp1.offset(GN_out as isize) = (*out.offset(i as isize))
                                            [1 as ::core::ffi::c_int as usize];
                                    }
                                    i += 1;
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
    fftw_destroy_plan(p);
    tmp0 = 4.0f64 * PI
        / (CGlobals::Ngrid1 * CGlobals::Ngrid2 * CGlobals::Ngrid3) as ::core::ffi::c_double;
    'port_c_scope_37858: {
        k1 = 0 as ::core::ffi::c_int;
        while k1 < CGlobals::Ngrid1 {
            'port_c_scope_38526: {
                'port_c_scope_38527: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < CGlobals::Ngrid2 {
                        'port_c_scope_38531: {
                            'port_c_scope_38532: {
                                k3 = 0 as ::core::ffi::c_int;
                                while k3 < CGlobals::Ngrid3 {
                                    'port_c_scope_38536: {
                                        GN_in = k1 * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                            + k2 * CGlobals::Ngrid3
                                            + k3;
                                        if k1 < CGlobals::Ngrid1 / 2 as ::core::ffi::c_int {
                                            sk1 = k1 as ::core::ffi::c_double;
                                        } else {
                                            sk1 = (k1 - CGlobals::Ngrid1) as ::core::ffi::c_double;
                                        }
                                        if k2 < CGlobals::Ngrid2 / 2 as ::core::ffi::c_int {
                                            sk2 = k2 as ::core::ffi::c_double;
                                        } else {
                                            sk2 = (k2 - CGlobals::Ngrid2) as ::core::ffi::c_double;
                                        }
                                        if k3 < CGlobals::Ngrid3 / 2 as ::core::ffi::c_int {
                                            sk3 = k3 as ::core::ffi::c_double;
                                        } else {
                                            sk3 = (k3 - CGlobals::Ngrid3) as ::core::ffi::c_double;
                                        }
                                        Gx = sk1
                                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                            + sk2
                                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                    [1 as ::core::ffi::c_int as usize]
                                            + sk3
                                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                    [1 as ::core::ffi::c_int as usize];
                                        Gy = sk1
                                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                            + sk2
                                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                    [2 as ::core::ffi::c_int as usize]
                                            + sk3
                                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                    [2 as ::core::ffi::c_int as usize];
                                        Gz = sk1
                                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                            + sk2
                                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                    [3 as ::core::ffi::c_int as usize]
                                            + sk3
                                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                    [3 as ::core::ffi::c_int as usize];
                                        fac_invG2 = tmp0 / (Gx * Gx + Gy * Gy + Gz * Gz);
                                        if k1 == 0 as ::core::ffi::c_int
                                            && k2 == 0 as ::core::ffi::c_int
                                            && k3 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_38547: {
                                                *ReTmp1.offset(GN_in as isize) = 0.0f64;
                                                *ImTmp1.offset(GN_in as isize) = 0.0f64;
                                            }
                                        } else {
                                            'port_c_scope_38548: {
                                                *ReTmp1.offset(GN_in as isize) *= fac_invG2;
                                                *ImTmp1.offset(GN_in as isize) *= fac_invG2;
                                            }
                                        }
                                    }
                                    k3 += 1;
                                }
                            }
                        }
                        k2 += 1;
                    }
                }
            }
            k1 += 1;
        }
    }
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid3,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_37860: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Ngrid1 {
            'port_c_scope_38346: {
                'port_c_scope_38347: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Ngrid2 {
                        'port_c_scope_38351: {
                            GN_in = i * CGlobals::Ngrid2 * CGlobals::Ngrid3 + j * CGlobals::Ngrid3;
                            'port_c_scope_38353: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Ngrid3 {
                                    'port_c_scope_38428: {
                                        (*r#in.offset(k as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *ReTmp1.offset((GN_in + k) as isize);
                                        (*r#in.offset(k as isize))
                                            [1 as ::core::ffi::c_int as usize] =
                                            *ImTmp1.offset((GN_in + k) as isize);
                                    }
                                    k += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_38355: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Ngrid3 {
                                    'port_c_scope_38359: {
                                        GN_out = k * CGlobals::Ngrid1 * CGlobals::Ngrid2
                                            + i * CGlobals::Ngrid2
                                            + j;
                                        *ReTmp2.offset(GN_out as isize) = (*out.offset(k as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp2.offset(GN_out as isize) = (*out.offset(k as isize))
                                            [1 as ::core::ffi::c_int as usize];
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
    fftw_destroy_plan(p);
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid2,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_37863: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::Ngrid3 {
            'port_c_scope_38161: {
                'port_c_scope_38162: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Ngrid1 {
                        'port_c_scope_38166: {
                            GN_in = k * CGlobals::Ngrid1 * CGlobals::Ngrid2 + i * CGlobals::Ngrid2;
                            'port_c_scope_38168: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Ngrid2 {
                                    'port_c_scope_38243: {
                                        (*r#in.offset(j as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *ReTmp2.offset((GN_in + j) as isize);
                                        (*r#in.offset(j as isize))
                                            [1 as ::core::ffi::c_int as usize] =
                                            *ImTmp2.offset((GN_in + j) as isize);
                                    }
                                    j += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_38170: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Ngrid2 {
                                    'port_c_scope_38174: {
                                        GN_out = j * CGlobals::Ngrid3 * CGlobals::Ngrid1
                                            + k * CGlobals::Ngrid1
                                            + i;
                                        *ReTmp1.offset(GN_out as isize) = (*out.offset(j as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp1.offset(GN_out as isize) = (*out.offset(j as isize))
                                            [1 as ::core::ffi::c_int as usize];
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
    fftw_destroy_plan(p);
    p = fftw_plan_dft_1d(
        CGlobals::Ngrid1,
        r#in,
        out,
        1 as ::core::ffi::c_int,
        FFTW_ESTIMATE,
    );
    'port_c_scope_37866: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::Ngrid2 {
            'port_c_scope_37968: {
                'port_c_scope_37969: {
                    k = 0 as ::core::ffi::c_int;
                    while k < CGlobals::Ngrid3 {
                        'port_c_scope_37973: {
                            GN_in = j * CGlobals::Ngrid3 * CGlobals::Ngrid1 + k * CGlobals::Ngrid1;
                            'port_c_scope_37975: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Ngrid1 {
                                    'port_c_scope_38055: {
                                        (*r#in.offset(i as isize))
                                            [0 as ::core::ffi::c_int as usize] =
                                            *ReTmp1.offset((GN_in + i) as isize);
                                        (*r#in.offset(i as isize))
                                            [1 as ::core::ffi::c_int as usize] =
                                            *ImTmp1.offset((GN_in + i) as isize);
                                    }
                                    i += 1;
                                }
                            }
                            fftw_execute(p);
                            'port_c_scope_37977: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Ngrid1 {
                                    'port_c_scope_37981: {
                                        GN_out = i * CGlobals::Ngrid2 * CGlobals::Ngrid3
                                            + j * CGlobals::Ngrid3
                                            + k;
                                        *ReTmp2.offset(GN_out as isize) = (*out.offset(i as isize))
                                            [0 as ::core::ffi::c_int as usize];
                                        *ImTmp2.offset(GN_out as isize) = (*out.offset(i as isize))
                                            [1 as ::core::ffi::c_int as usize];
                                    }
                                    i += 1;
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
    fftw_destroy_plan(p);
    'port_c_scope_37868: {
        GN = 0 as ::core::ffi::c_int;
        while GN < CGlobals::TNumGrid {
            'port_c_scope_37935: {
                *work2_on_grid.offset(GN as isize) = *ReTmp2.offset(GN as isize);
            }
            GN += 1;
        }
    }
    free(ReTmp1 as *mut ::core::ffi::c_void);
    free(ImTmp1 as *mut ::core::ffi::c_void);
    free(ReTmp2 as *mut ::core::ffi::c_void);
    free(ImTmp2 as *mut ::core::ffi::c_void);
    fftw_free(r#in as *mut ::core::ffi::c_void);
    fftw_free(out as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Calc_HF_Vx_single(
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut myid1: ::core::ffi::c_int,
    mut numprocs1: ::core::ffi::c_int,
    mut myworld1: ::core::ffi::c_int,
    mut size_H1: ::core::ffi::c_int,
    mut is2: *mut ::core::ffi::c_int,
    mut ie2: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut MPI_CommWD1: *mut MPI_Comm,
    mut Comm_World_StartID1: *mut ::core::ffi::c_int,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut ::core::ffi::c_double,
    mut DM1: *mut ::core::ffi::c_double,
    mut EDM1: *mut ::core::ffi::c_double,
    mut PDM1: *mut ::core::ffi::c_double,
    mut Work1: *mut ::core::ffi::c_double,
    mut EVec1: *mut *mut ::core::ffi::c_double,
    mut SP_NZeros: *mut ::core::ffi::c_int,
    mut SP_Atoms: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut kmin: ::core::ffi::c_int = 0;
    let mut kmax: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut GN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Nmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut orb: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut orb1: ::core::ffi::c_int = 0;
    let mut orb2: ::core::ffi::c_int = 0;
    let mut phi_on_grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut b_on_grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut work1_on_grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut work2_on_grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ev: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut asum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut proj_chi: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut stime1: ::core::ffi::c_double = 0.;
    let mut etime1: ::core::ffi::c_double = 0.;
    dtime(&raw mut stime);
    kmin = *is2.offset(myid1 as isize);
    kmax = *ie2.offset(myid1 as isize);
    spin = 0 as ::core::ffi::c_int;
    'port_c_scope_40470: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_41775: {
                *Work1.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    Nmax = CGlobals::Cluster_HOMO[0 as ::core::ffi::c_int as usize];
    work1_on_grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    work2_on_grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::TNumGrid as size_t),
    ) as *mut ::core::ffi::c_double;
    phi_on_grid = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_40475: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_41682: {
                let fresh22 = &raw mut *phi_on_grid.offset(i as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNumGrid as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_41684: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::TNumGrid {
                        'port_c_scope_41688: {
                            *(*phi_on_grid.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    b_on_grid = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_40477: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_41618: {
                let fresh23 = &raw mut *b_on_grid.offset(i as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::TNumGrid as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_41620: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::TNumGrid {
                        'port_c_scope_41624: {
                            *(*b_on_grid.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nmax as size_t)
            .wrapping_mul(Nmax as size_t),
    ) as *mut ::core::ffi::c_double;
    ev = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Nmax as size_t),
    ) as *mut ::core::ffi::c_double;
    asum = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    proj_chi = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_40482: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_41369: {
                'port_c_scope_41370: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n {
                        'port_c_scope_41504: {
                            i0 = i * (kmax - kmin + 1 as ::core::ffi::c_int)
                                + orb
                                + 1 as ::core::ffi::c_int
                                - kmin;
                            *Work1.offset(i as isize) =
                                *(*EVec1.offset(spin as isize)).offset(i0 as isize);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_41371: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_41375: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(Gc_AN as isize) - 1 as ::core::ffi::c_int;
                            'port_c_scope_41380: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_41384: {
                                        GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        'port_c_scope_41386: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_41390: {
                                                    *(*phi_on_grid.offset(orb as isize))
                                                        .offset(GN as isize) += *Work1
                                                        .offset((Anum + i) as isize)
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Nc += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            orb += 1;
        }
    }
    'port_c_scope_40483: {
        orb1 = 0 as ::core::ffi::c_int;
        while orb1 < Nmax {
            'port_c_scope_41220: {
                'port_c_scope_41221: {
                    orb2 = 0 as ::core::ffi::c_int;
                    while orb2 < Nmax {
                        'port_c_scope_41225: {
                            'port_c_scope_41226: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_41313: {
                                        *work1_on_grid.offset(GN as isize) = *(*phi_on_grid
                                            .offset(orb1 as isize))
                                        .offset(GN as isize)
                                            * *(*phi_on_grid.offset(orb2 as isize))
                                                .offset(GN as isize);
                                    }
                                    GN += 1;
                                }
                            }
                            Exchange_Poisson(work1_on_grid, work2_on_grid);
                            'port_c_scope_41230: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_41234: {
                                        *(*b_on_grid.offset(orb1 as isize)).offset(GN as isize) -=
                                            *work2_on_grid.offset(GN as isize)
                                                * *(*phi_on_grid.offset(orb2 as isize))
                                                    .offset(GN as isize);
                                    }
                                    GN += 1;
                                }
                            }
                        }
                        orb2 += 1;
                    }
                }
            }
            orb1 += 1;
        }
    }
    'port_c_scope_40484: {
        orb1 = 0 as ::core::ffi::c_int;
        while orb1 < Nmax {
            'port_c_scope_41135: {
                'port_c_scope_41136: {
                    orb2 = 0 as ::core::ffi::c_int;
                    while orb2 < Nmax {
                        'port_c_scope_41140: {
                            sum = 0.0f64;
                            'port_c_scope_41142: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_41165: {
                                        sum += *(*b_on_grid.offset(orb1 as isize))
                                            .offset(GN as isize)
                                            * *(*phi_on_grid.offset(orb2 as isize))
                                                .offset(GN as isize);
                                    }
                                    GN += 1;
                                }
                            }
                            *B.offset((orb1 * Nmax + orb2) as isize) = sum * CGlobals::GridVol;
                        }
                        orb2 += 1;
                    }
                }
            }
            orb1 += 1;
        }
    }
    Eigen_lapack3(B, ev, Nmax, Nmax);
    'port_c_scope_40486: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_41098: {
                printf(
                    b"VVV1 orb=%2d ev=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    orb,
                    *ev.offset(orb as isize),
                );
            }
            orb += 1;
        }
    }
    'port_c_scope_40487: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_41071: {
                *ev.offset(orb as isize) = 1.0f64 / *ev.offset(orb as isize);
            }
            orb += 1;
        }
    }
    'port_c_scope_40488: {
        orb1 = 0 as ::core::ffi::c_int;
        while orb1 < Nmax {
            'port_c_scope_40967: {
                'port_c_scope_40968: {
                    GN = 0 as ::core::ffi::c_int;
                    while GN < CGlobals::TNumGrid {
                        'port_c_scope_41039: {
                            *(*phi_on_grid.offset(orb1 as isize)).offset(GN as isize) = 0.0f64;
                        }
                        GN += 1;
                    }
                }
                'port_c_scope_40969: {
                    orb2 = 0 as ::core::ffi::c_int;
                    while orb2 < Nmax {
                        'port_c_scope_40973: {
                            tmp = *B.offset((orb1 * Nmax + orb2) as isize);
                            'port_c_scope_40975: {
                                GN = 0 as ::core::ffi::c_int;
                                while GN < CGlobals::TNumGrid {
                                    'port_c_scope_40979: {
                                        *(*phi_on_grid.offset(orb1 as isize))
                                            .offset(GN as isize) +=
                                            *(*b_on_grid.offset(orb2 as isize)).offset(GN as isize)
                                                * tmp;
                                    }
                                    GN += 1;
                                }
                            }
                        }
                        orb2 += 1;
                    }
                }
            }
            orb1 += 1;
        }
    }
    'port_c_scope_40489: {
        i = 0 as ::core::ffi::c_int;
        while i < n * n {
            'port_c_scope_40943: {
                *CGlobals::Hex.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_40490: {
        orb = 0 as ::core::ffi::c_int;
        while orb < Nmax {
            'port_c_scope_40677: {
                'port_c_scope_40678: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_40743: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(Gc_AN as isize) - 1 as ::core::ffi::c_int;
                            'port_c_scope_40748: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_40872: {
                                        *asum.offset(i as isize) = 0.0f64;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_40749: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_40787: {
                                        GN = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        tmp = *(*phi_on_grid.offset(orb as isize))
                                            .offset(GN as isize);
                                        'port_c_scope_40790: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_40794: {
                                                    *asum.offset(i as isize) += tmp
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Nc += 1;
                                }
                            }
                            'port_c_scope_40750: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_40754: {
                                        *proj_chi.offset((Anum + i) as isize) =
                                            *asum.offset(i as isize) * CGlobals::GridVol;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
                'port_c_scope_40679: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n {
                        'port_c_scope_40683: {
                            'port_c_scope_40684: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_40688: {
                                        *CGlobals::Hex.offset((i * n + j) as isize) += *proj_chi
                                            .offset(i as isize)
                                            * *proj_chi.offset(j as isize)
                                            * *ev.offset(orb as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            orb += 1;
        }
    }
    'port_c_scope_40491: {
        i = 0 as ::core::ffi::c_int;
        while i < n * n {
            'port_c_scope_40624: {
                *CGlobals::Hex.offset(i as isize) = 0.98f64 * *CGlobals::Hex0.offset(i as isize)
                    + 0.02f64 * *CGlobals::Hex.offset(i as isize);
                *CGlobals::Hex0.offset(i as isize) = *CGlobals::Hex.offset(i as isize);
            }
            i += 1;
        }
    }
    free(work1_on_grid as *mut ::core::ffi::c_void);
    free(work2_on_grid as *mut ::core::ffi::c_void);
    'port_c_scope_40494: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_40587: {
                free(*phi_on_grid.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(phi_on_grid as *mut ::core::ffi::c_void);
    'port_c_scope_40496: {
        i = 0 as ::core::ffi::c_int;
        while i < Nmax {
            'port_c_scope_40555: {
                free(*b_on_grid.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b_on_grid as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(ev as *mut ::core::ffi::c_void);
    free(asum as *mut ::core::ffi::c_void);
    free(proj_chi as *mut ::core::ffi::c_void);
    dtime(&raw mut etime);
    return etime - stime;
}
unsafe extern "C" fn Patch2Full_Cluster(
    mut RH: *mut *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut tnum: ::core::ffi::c_int = 0;
    let mut num_orbitals: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_Matomnum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut H1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    My_Matomnum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    *My_NZeros.offset(myid as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_36032: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_36870: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_36875: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_36892: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                            num += tnoB;
                        }
                        LB_AN += 1;
                    }
                }
                *My_NZeros.offset(myid as isize) += tnoA * num;
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_36033: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36835: {
                MPI_Bcast(
                    My_NZeros.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    tnum = 0 as ::core::ffi::c_int;
    'port_c_scope_36035: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36811: {
                tnum += *My_NZeros.offset(ID as isize);
            }
            ID += 1;
        }
    }
    *is1.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *ie1.offset(0 as ::core::ffi::c_int as isize) =
        *My_NZeros.offset(0 as ::core::ffi::c_int as isize) - 1 as ::core::ffi::c_int;
    'port_c_scope_36038: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36742: {
                *is1.offset(ID as isize) =
                    *ie1.offset((ID - 1 as ::core::ffi::c_int) as isize) + 1 as ::core::ffi::c_int;
                *ie1.offset(ID as isize) = *is1.offset(ID as isize)
                    + *My_NZeros.offset(ID as isize)
                    - 1 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    *My_Matomnum.offset(myid as isize) = CGlobals::Matomnum;
    'port_c_scope_36040: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36699: {
                MPI_Bcast(
                    My_Matomnum.offset(ID as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_36042: {
        ID = 1 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36657: {
                *is2.offset(ID as isize) = *is2.offset((ID - 1 as ::core::ffi::c_int) as isize)
                    + *My_Matomnum.offset((ID - 1 as ::core::ffi::c_int) as isize);
            }
            ID += 1;
        }
    }
    'port_c_scope_36043: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_36623: {
                *order_GA.offset(
                    (*is2.offset(myid as isize) + MA_AN - 1 as ::core::ffi::c_int) as isize,
                ) = *CGlobals::M2G.offset(MA_AN as isize);
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_36044: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36579: {
                MPI_Bcast(
                    order_GA.offset(*is2.offset(ID as isize) as isize) as *mut ::core::ffi::c_int
                        as *mut ::core::ffi::c_void,
                    *My_Matomnum.offset(ID as isize),
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_36046: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_36537: {
                *MP.offset(i as isize) = Anum;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    H1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((tnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    k = *is1.offset(myid as isize);
    'port_c_scope_36050: {
        MA_AN = 1 as ::core::ffi::c_int;
        while MA_AN <= CGlobals::Matomnum {
            'port_c_scope_36365: {
                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_36369: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_36373: {
                            'port_c_scope_36374: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_36378: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_36382: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_36386: {
                                                    *H1.offset(k as isize) = *(*(*(*RH
                                                        .offset(MA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    k += 1;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    LB_AN += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            MA_AN += 1;
        }
    }
    'port_c_scope_36051: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_36314: {
                k = *is1.offset(ID as isize);
                MPI_Bcast(
                    H1.offset(k as isize) as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                    *My_NZeros.offset(ID as isize),
                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                    ID,
                    CGlobals::mpi_comm_level1,
                );
            }
            ID += 1;
        }
    }
    'port_c_scope_36052: {
        i = 0 as ::core::ffi::c_int;
        while i < NUM * NUM {
            'port_c_scope_36291: {
                *H.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_36054: {
        AN = 1 as ::core::ffi::c_int;
        while AN <= CGlobals::atomnum {
            'port_c_scope_36114: {
                GA_AN = *order_GA.offset(AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_36119: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_36123: {
                            'port_c_scope_36124: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_36128: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(GB_AN as isize);
                                        'port_c_scope_36133: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_36137: {
                                                    *H.offset(
                                                        (NUM * (Bnum + j) + Anum + i) as isize,
                                                    ) += *H1.offset(k as isize);
                                                    k += 1;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    LB_AN += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            AN += 1;
        }
    }
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(My_Matomnum as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(H1 as *mut ::core::ffi::c_void);
}
pub const FFTW_ESTIMATE: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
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
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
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
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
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
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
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
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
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
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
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
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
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
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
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
        pub(super) static mut filename: [::core::ffi::c_char; 500];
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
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
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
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
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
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
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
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
        pub(super) static mut dc_Type: ::core::ffi::c_int;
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
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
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
    #[no_mangle]
    pub static mut Hex0: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    unsafe extern "C" {
        pub(super) static mut Hex: *mut ::core::ffi::c_double;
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
#[repr(C)]
pub struct fftw_plan_s {
    _private: [u8; 0],
}
