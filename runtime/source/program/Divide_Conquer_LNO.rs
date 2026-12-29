// Original source: source/Divide_Conquer_LNO.c.
// /**********************************************************************
//   Divide_Conquer_LNO.c:
//
//      Divide_Conquer_LNO.c is a subroutine to perform a divide and conquer
//      method with a coarse graining representation of buffer region by
//      localized natual orbitals for the eigenvalue problem.
//
//   Log of Divide_Conquer_LNO.c:
//
//      21/Feb./2018  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
    fn LNO(
        mode: *mut ::core::ffi::c_char,
        SCF_iter: ::core::ffi::c_int,
        OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
        Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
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
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn dgemm_(
        transa: *mut ::core::ffi::c_char,
        transb: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        k: *mut ::core::ffi::c_int,
        alpha: *mut ::core::ffi::c_double,
        a: *mut ::core::ffi::c_double,
        lda: *mut ::core::ffi::c_int,
        b: *mut ::core::ffi::c_double,
        ldb: *mut ::core::ffi::c_int,
        beta: *mut ::core::ffi::c_double,
        c__: *mut ::core::ffi::c_double,
        ldc: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    );
    fn Eigen_lapack_d(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Divide_Conquer_LNO(
    mut mode: *mut ::core::ffi::c_char,
    mut MD_iter: ::core::ffi::c_int,
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut time0: ::core::ffi::c_double = 0.;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_10370: {
            time0 = DC_Col(
                mode,
                MD_iter,
                SCF_iter,
                SucceedReadingDMfile,
                Hks,
                OLP0,
                CDM,
                EDM,
                Eele0,
                Eele1,
            );
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10373: {
            time0 = DC_NonCol(
                mode,
                MD_iter,
                SCF_iter,
                SucceedReadingDMfile,
                Hks,
                ImNL,
                OLP0,
                CDM,
                EDM,
                Eele0,
                Eele1,
            );
        }
    }
    return time0;
}
unsafe extern "C" fn DC_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut MD_iter: ::core::ffi::c_int,
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM2: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    static mut BLAS_allocate_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut BLAS_OLP: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    let mut BLAS_H: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut BLAS_C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LNO_recalc_flag: ::core::ffi::c_int = 0;
    let mut Mi: ::core::ffi::c_int = 0;
    let mut Mj: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut ne: ::core::ffi::c_int = 0;
    let mut BM: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut BK: ::core::ffi::c_int = 0;
    let mut ni: ::core::ffi::c_int = 0;
    let mut nj: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut iwan: ::core::ffi::c_int = 0;
    let mut jwan: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ino: ::core::ffi::c_int = 0;
    let mut jno: ::core::ffi::c_int = 0;
    let mut size_Residues: ::core::ffi::c_int = 0;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumS: ::core::ffi::c_double = 0.;
    let mut sumH: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut My_Num_State_1d: ::core::ffi::c_double = 0.;
    let mut Num_State_1d: ::core::ffi::c_double = 0.;
    let mut My_Num_State_2d: ::core::ffi::c_double = 0.;
    let mut Num_State_2d: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut ex: ::core::ffi::c_double = 0.;
    let mut ex1: ::core::ffi::c_double = 0.;
    let mut coe: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut Erange: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut Sc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stmp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Htmp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EVal: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut PDOS_DC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut CDM_1: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut EDM_1: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Max_Msize: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    static mut LO_HO_allocate_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut LO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    static mut HO_TC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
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
    let mut Spin_MPI_flag: ::core::ffi::c_int = 0;
    let mut Eigen_MPI_flag: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum4: ::core::ffi::c_double = 0.;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1s: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    size_Residues = 0 as ::core::ffi::c_int;
    dtime(&raw mut TStime);
    if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_46361: {
            'port_c_scope_46362: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_46420: {
                        free(*LO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(LO_TC as *mut ::core::ffi::c_void);
            'port_c_scope_46364: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_46392: {
                        free(*HO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(HO_TC as *mut ::core::ffi::c_void);
            LO_HO_allocate_flag = 0 as ::core::ffi::c_int;
            free(BLAS_OLP as *mut ::core::ffi::c_void);
            BLAS_allocate_flag = 0 as ::core::ffi::c_int;
            return 0.0f64;
        }
    }
    My_TZ = 0.0f64;
    'port_c_scope_32436: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_46321: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    LNO_recalc_flag = 1 as ::core::ffi::c_int;
    if LNO_recalc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_46263: {
            time0 = LNO(mode, SCF_iter, OLP0, Hks, CDM);
        }
    }
    if CGlobals::atomnum <= numprocs0 {
        'port_c_scope_46150: {
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
                &raw mut myid1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                &raw mut myid2,
            );
            Eigen_MPI_flag = 1 as ::core::ffi::c_int;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_46184: {
                    Spin_MPI_flag = 0 as ::core::ffi::c_int;
                }
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_46187: {
                    if numprocs1 == 1 as ::core::ffi::c_int {
                        Spin_MPI_flag = 0 as ::core::ffi::c_int;
                    } else {
                        Spin_MPI_flag = 1 as ::core::ffi::c_int;
                    }
                }
            }
        }
    } else {
        'port_c_scope_46151: {
            numprocs1 = 1 as ::core::ffi::c_int;
            myid1 = 0 as ::core::ffi::c_int;
            numprocs2 = 1 as ::core::ffi::c_int;
            myid2 = 0 as ::core::ffi::c_int;
            Eigen_MPI_flag = 0 as ::core::ffi::c_int;
            Spin_MPI_flag = 0 as ::core::ffi::c_int;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_46113: {
            CGlobals::Matomnum = 1 as ::core::ffi::c_int;
            MPI_Bcast(
                CGlobals::M2G.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int
                    as *mut ::core::ffi::c_void,
                CGlobals::Matomnum + 1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
            );
        }
    }
    if Spin_MPI_flag == 1 as ::core::ffi::c_int
        && CGlobals::myworld2_DCLNO == 1 as ::core::ffi::c_int
    {
        'port_c_scope_45784: {
            Mc_AN = 1 as ::core::ffi::c_int;
            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            CDM_1 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_45790: {
                h_AN = 0 as ::core::ffi::c_int;
                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                    'port_c_scope_45938: {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                        let fresh8 = &raw mut *CDM_1.offset(h_AN as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(tno1 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_45943: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_45947: {
                                    let fresh9 =
                                        &raw mut *(*CDM_1.offset(h_AN as isize)).offset(i as isize);
                                    *fresh9 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(tno2 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_45949: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tno2 {
                                            *(*(*CDM_1.offset(h_AN as isize)).offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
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
            EDM_1 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_45792: {
                h_AN = 0 as ::core::ffi::c_int;
                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                    'port_c_scope_45796: {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                        let fresh10 = &raw mut *EDM_1.offset(h_AN as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(tno1 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_45801: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_45805: {
                                    let fresh11 =
                                        &raw mut *(*EDM_1.offset(h_AN as isize)).offset(i as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(tno2 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_45807: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tno2 {
                                            *(*(*EDM_1.offset(h_AN as isize)).offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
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
    }
    if LO_HO_allocate_flag == 1 as ::core::ffi::c_int && SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_45710: {
            'port_c_scope_45711: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_45756: {
                        free(*LO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(LO_TC as *mut ::core::ffi::c_void);
            'port_c_scope_45713: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_45728: {
                        free(*HO_TC.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(HO_TC as *mut ::core::ffi::c_void);
            LO_HO_allocate_flag = 0 as ::core::ffi::c_int;
        }
    }
    if LO_HO_allocate_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_45615: {
            LO_TC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_45617: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_45669: {
                        let fresh12 = &raw mut *LO_TC.offset(spin as isize);
                        *fresh12 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                (CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                    }
                    spin += 1;
                }
            }
            HO_TC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_45619: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 2 as ::core::ffi::c_int {
                    'port_c_scope_45629: {
                        let fresh13 = &raw mut *HO_TC.offset(spin as isize);
                        *fresh13 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                (CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                    }
                    spin += 1;
                }
            }
            LO_HO_allocate_flag = 1 as ::core::ffi::c_int;
        }
    }
    Sc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Stmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Htmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Max_Msize = 0 as ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_32458: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_45191: {
                let fresh14 = &raw mut *EVal.offset(spin as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_45193: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_45197: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_45244: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN_DCLNO
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    *CGlobals::SNAN_DCLNO
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    n2 = 1 as ::core::ffi::c_int;
                                    *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_45245: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Anum = 1 as ::core::ffi::c_int;
                                    'port_c_scope_45248: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) {
                                            'port_c_scope_45330: {
                                                Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(i as isize);
                                                wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                                Anum +=
                                                    *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_45249: {
                                        i = *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int;
                                        while i
                                            <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_45276: {
                                                Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(i as isize);
                                                Anum += *CGlobals::LNO_Num.offset(Gi as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    NUM = Anum - 1 as ::core::ffi::c_int;
                                    *Msize.offset(Mc_AN as isize) = NUM;
                                    n2 = NUM + 3 as ::core::ffi::c_int;
                                }
                            }
                            if Max_Msize < *Msize.offset(Mc_AN as isize) {
                                Max_Msize = *Msize.offset(Mc_AN as isize);
                            }
                            m_size += n2;
                            let fresh15 =
                                &raw mut *(*EVal.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_45162: {
            MPI_Bcast(
                &raw mut Max_Msize as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
            );
        }
    }
    if BLAS_allocate_flag == 1 as ::core::ffi::c_int && LNO_recalc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_45141: {
            free(BLAS_OLP as *mut ::core::ffi::c_void);
            BLAS_allocate_flag = 0 as ::core::ffi::c_int;
        }
    }
    if BLAS_allocate_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_45107: {
            BLAS_OLP = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Max_Msize as size_t)
                    .wrapping_mul(Max_Msize as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            BLAS_allocate_flag = 1 as ::core::ffi::c_int;
        }
    }
    BLAS_H = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Msize as size_t)
            .wrapping_mul(Max_Msize as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    BLAS_C = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Max_Msize as size_t)
            .wrapping_mul(Max_Msize as size_t),
    ) as *mut ::core::ffi::c_double;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_32466: {
        i = 0 as ::core::ffi::c_int;
        while i < Max_Msize + 2 as ::core::ffi::c_int {
            'port_c_scope_45010: {
                let fresh16 = &raw mut *C.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_44864: {
            PrintMemory(
                b"Divide_Conquer_LNO: EVal\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: ko\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: C\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_OLP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_H\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_C\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_44824: {
            'port_c_scope_44825: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_44829: {
                        printf(
                            b"<DC> myid0=%i Mc_AN=%2d Gc_AN=%2d Msize=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid0,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    if Eigen_MPI_flag == 0 as ::core::ffi::c_int
        || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
    {
        'port_c_scope_44569: {
            Residues = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
                    as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_44571: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_44575: {
                        let fresh17 = &raw mut *Residues.offset(spin as isize);
                        *fresh17 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(CGlobals::Matomnum as size_t),
                        )
                            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_44577: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum {
                                'port_c_scope_44581: {
                                    Gc_AN = *CGlobals::M2G
                                        .offset((Mc_AN + 1 as ::core::ffi::c_int) as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    n2 = *Msize.offset((Mc_AN + 1 as ::core::ffi::c_int) as isize)
                                        + 2 as ::core::ffi::c_int;
                                    let fresh18 = &raw mut *(*Residues.offset(spin as isize))
                                        .offset(Mc_AN as isize);
                                    *fresh18 =
                                        malloc(
                                            (::core::mem::size_of::<
                                                *mut *mut *mut ::core::ffi::c_double,
                                            >()
                                                as size_t)
                                                .wrapping_mul(
                                                    (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                        + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_44587: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_44591: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                let fresh19 = &raw mut *(*(*Residues
                                                    .offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh19 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno1 as size_t),
                                                )
                                                    as *mut *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_44596: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_44600: {
                                                            let fresh20 =
                                                                &raw mut *(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize);
                                                            *fresh20 = malloc(
                                                                (::core::mem::size_of::<
                                                                    *mut ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno2 as size_t),
                                                            )
                                                                as *mut *mut ::core::ffi::c_double;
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
                    spin += 1;
                }
            }
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_32473: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_44461: {
                let fresh21 = &raw mut *PDOS_DC.offset(spin as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::Matomnum as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_44463: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum {
                        'port_c_scope_44467: {
                            n2 = *Msize.offset((Mc_AN + 1 as ::core::ffi::c_int) as isize)
                                + 3 as ::core::ffi::c_int;
                            m_size += n2;
                            let fresh22 =
                                &raw mut *(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh22 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_44438: {
            PrintMemory(
                b"Divide_Conquer_LNO: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    'port_c_scope_32475: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs0 {
            'port_c_scope_44089: {
                IDS = (myid0 + ID) % numprocs0;
                IDR = (myid0 - ID + numprocs0) % numprocs0;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_44094: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_44199: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_44210: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_44246: {
                                            'port_c_scope_44247: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_44251: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_44256: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_44260: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    size1 += tno1 * tno2;
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                *Snd_H_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_44200: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_44141: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_44142: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_44095: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_32477: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs0 {
            'port_c_scope_43442: {
                IDS = (myid0 + ID) % numprocs0;
                IDR = (myid0 - ID + numprocs0) % numprocs0;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_43447: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_43770: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                if firsttime != 0 {
                                    'port_c_scope_43994: {
                                        PrintMemory(
                                            b"Divide_Conquer_LNO: tmp_array\0" as *const u8
                                                as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as usize)
                                                .wrapping_mul(size1 as usize)
                                                as ::core::ffi::c_long,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                        );
                                    }
                                }
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_43775: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_43806: {
                                            'port_c_scope_43807: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_43811: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_43816: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_43820: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_43824: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_43828: {
                                                                                'port_c_scope_43829: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_43833: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
                                                                                                .offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_43484: {
                                size2 = *Rcv_H_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                if firsttime != 0 {
                                    'port_c_scope_43716: {
                                        PrintMemory(
                                            b"Divide_Conquer_LNO: tmp_array2\0" as *const u8
                                                as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as usize)
                                                .wrapping_mul(size2 as usize)
                                                as ::core::ffi::c_long,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                        );
                                    }
                                }
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_43490: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_43501: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_43503: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_43507: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_43512: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_43516: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_43520: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_43524: {
                                                                                'port_c_scope_43525: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_43529: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_43452: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_41891: {
            'port_c_scope_41892: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_43080: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_43085: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_43190: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_43201: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_43237: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_43242: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_43246: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_43250: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_43254: {
                                                                            'port_c_scope_43255: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_43259: {
                                                                                        size1 += 1;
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
                                                n += 1;
                                            }
                                        }
                                        *Snd_S_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_43191: {
                                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_43132: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_S_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_43133: {
                                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_43086: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_41894: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_42503: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_42508: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_42798: {
                                        size1 = *Snd_S_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_42802: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_42833: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_42838: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_42842: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_42846: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_42850: {
                                                                            'port_c_scope_42851: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_42855: {
                                                                                        *tmp_array.offset(num as isize) = *(*(*(*OLP0
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_42546: {
                                        size2 = *Rcv_S_Size.offset(IDR as isize);
                                        tmp_array2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_42552: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_42563: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_42568: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_42572: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_42576: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_42580: {
                                                                            'port_c_scope_42581: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_42585: {
                                                                                        *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_42513: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        free(tmp_array as *mut ::core::ffi::c_void);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
            if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_41897: {
                    if CGlobals::myworld2_DCLNO == 0 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_41926: {
                            size1 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_42220: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_42407: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        size1 += tno1 * tno2;
                                    }
                                    h_AN += 1;
                                }
                            }
                            tmp_array = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(size1 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            size1 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_42227: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_42265: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_42269: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_42273: {
                                                    'port_c_scope_42274: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_42278: {
                                                                *tmp_array.offset(size1 as isize) =
                                                                    *(*(*(*OLP0
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                size1 += 1;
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
                            MPI_Isend(
                                tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                size1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *CGlobals::Comm_World_StartID2_DCLNO
                                    .offset(1 as ::core::ffi::c_int as isize),
                                tag,
                                *CGlobals::MPI_CommWD1_DCLNO
                                    .offset(CGlobals::myworld1_DCLNO as isize),
                                &raw mut request,
                            );
                        }
                    } else if CGlobals::myworld2_DCLNO == 1 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_41929: {
                            size2 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_41935: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_42125: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        size2 += tno1 * tno2;
                                    }
                                    h_AN += 1;
                                }
                            }
                            tmp_array2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(size2 as size_t),
                            )
                                as *mut ::core::ffi::c_double;
                            MPI_Recv(
                                tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                size2,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                0 as ::core::ffi::c_int,
                                tag,
                                *CGlobals::MPI_CommWD1_DCLNO
                                    .offset(CGlobals::myworld1_DCLNO as isize),
                                &raw mut stat,
                            );
                            size2 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_41943: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_41954: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_41958: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_41962: {
                                                    'port_c_scope_41963: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_41967: {
                                                                *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *tmp_array2
                                                                    .offset(size2 as isize);
                                                                size2 += 1;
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
                            free(tmp_array2 as *mut ::core::ffi::c_void);
                        }
                    }
                    if CGlobals::myworld2_DCLNO == 0 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_41901: {
                            MPI_Wait(&raw mut request, &raw mut stat);
                            free(tmp_array as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
        }
    }
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    'port_c_scope_32486: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_37199: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                Anum = 1 as ::core::ffi::c_int;
                'port_c_scope_37205: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) {
                        'port_c_scope_41720: {
                            *MP.offset(i as isize) = Anum;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                            Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_37206: {
                    i = *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                            + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                    {
                        'port_c_scope_41656: {
                            *MP.offset(i as isize) = Anum;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            Anum += *CGlobals::LNO_Num.offset(Gi as isize);
                        }
                        i += 1;
                    }
                }
                NUM = Anum - 1 as ::core::ffi::c_int;
                n2 = NUM + 3 as ::core::ffi::c_int;
                if numprocs2 <= NUM {
                    'port_c_scope_41515: {
                        'port_c_scope_41583: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                'port_c_scope_41587: {
                                    *is1.offset(ID as isize) =
                                        NUM * ID / numprocs2 + 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) =
                                        NUM * (ID + 1 as ::core::ffi::c_int) / numprocs2;
                                }
                                ID += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_41516: {
                        'port_c_scope_41517: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < NUM {
                                'port_c_scope_41552: {
                                    *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_41518: {
                            ID = NUM;
                            while ID < numprocs2 {
                                'port_c_scope_41522: {
                                    *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                    || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_39628: {
                        'port_c_scope_39629: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_39633: {
                                    'port_c_scope_39634: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i
                                            <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_39638: {
                                                ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(i as isize);
                                                iwan = *CGlobals::WhatSpecies.offset(ig as isize);
                                                ian =
                                                    *CGlobals::Spe_Total_CNO.offset(iwan as isize);
                                                ino = *CGlobals::LNO_Num.offset(ig as isize);
                                                Anum = *MP.offset(i as isize);
                                                Mi = *CGlobals::S_G2M.offset(ig as isize);
                                                'port_c_scope_39645: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j
                                                        <= *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            + *CGlobals::SNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_39649: {
                                                            kl = *(*(*CGlobals::RMI1
                                                                .offset(Mc_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            jg = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(j as isize);
                                                            jwan = *CGlobals::WhatSpecies
                                                                .offset(jg as isize);
                                                            jan = *CGlobals::Spe_Total_CNO
                                                                .offset(jwan as isize);
                                                            jno = *CGlobals::LNO_Num
                                                                .offset(jg as isize);
                                                            Bnum = *MP.offset(j as isize);
                                                            Mj = *CGlobals::S_G2M
                                                                .offset(jg as isize);
                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                'port_c_scope_39659: {
                                                                    if i <= *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        && j
                                                                            <= *CGlobals::FNAN_DCLNO
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                    {
                                                                        'port_c_scope_39924: {
                                                                            'port_c_scope_41141: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ian {
                                                                                    'port_c_scope_41229: {
                                                                                        'port_c_scope_41230: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jan {
                                                                                                'port_c_scope_41234: {
                                                                                                    *BLAS_H
                                                                                                        .offset(
                                                                                                            (spin * NUM * NUM
                                                                                                                + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                        ) = *(*(*(*(*Hks.offset(spin as isize)).offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_41144: {
                                                                                    'port_c_scope_41145: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ian {
                                                                                            'port_c_scope_41149: {
                                                                                                'port_c_scope_41150: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jan {
                                                                                                        'port_c_scope_41154: {
                                                                                                            *BLAS_OLP
                                                                                                                .offset(
                                                                                                                    (spin * NUM * NUM
                                                                                                                        + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                        + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                                ) = *(*(*(*OLP0.offset(Mi as isize)).offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize);
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    } else if i
                                                                        <= *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                        && *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                            < j
                                                                    {
                                                                        'port_c_scope_39927: {
                                                                            'port_c_scope_40871: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ian {
                                                                                    'port_c_scope_41002: {
                                                                                        'port_c_scope_41003: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jno {
                                                                                                'port_c_scope_41007: {
                                                                                                    sumH = 0.0f64;
                                                                                                    'port_c_scope_41009: {
                                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                                        while k < jan {
                                                                                                            'port_c_scope_41049: {
                                                                                                                sumH
                                                                                                                    += *(*(*(*(*Hks.offset(spin as isize)).offset(Mi as isize))
                                                                                                                        .offset(kl as isize))
                                                                                                                        .offset(m as isize))
                                                                                                                        .offset(k as isize)
                                                                                                                        * *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mj as isize))
                                                                                                                            .offset((n * jan + k) as isize);
                                                                                                            }
                                                                                                            k += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    *BLAS_H
                                                                                                        .offset(
                                                                                                            (spin * NUM * NUM
                                                                                                                + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                        ) = sumH;
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_40874: {
                                                                                    'port_c_scope_40875: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ian {
                                                                                            'port_c_scope_40879: {
                                                                                                'port_c_scope_40880: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jno {
                                                                                                        'port_c_scope_40884: {
                                                                                                            sumS = 0.0f64;
                                                                                                            'port_c_scope_40886: {
                                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                                while k < jan {
                                                                                                                    'port_c_scope_40926: {
                                                                                                                        sumS
                                                                                                                            += *(*(*(*OLP0.offset(Mi as isize)).offset(kl as isize))
                                                                                                                                .offset(m as isize))
                                                                                                                                .offset(k as isize)
                                                                                                                                * *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mj as isize))
                                                                                                                                    .offset((n * jan + k) as isize);
                                                                                                                    }
                                                                                                                    k += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            *BLAS_OLP
                                                                                                                .offset(
                                                                                                                    (spin * NUM * NUM
                                                                                                                        + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                        + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                                ) = sumS;
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    } else if *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        < i
                                                                        && j
                                                                            <= *CGlobals::FNAN_DCLNO
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                    {
                                                                        'port_c_scope_39930: {
                                                                            'port_c_scope_40499: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ian {
                                                                                    'port_c_scope_40796: {
                                                                                        'port_c_scope_40797: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jan {
                                                                                                'port_c_scope_40801: {
                                                                                                    *Hc.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_40500: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ino {
                                                                                    'port_c_scope_40682: {
                                                                                        'port_c_scope_40683: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jan {
                                                                                                'port_c_scope_40687: {
                                                                                                    sumH = 0.0f64;
                                                                                                    'port_c_scope_40689: {
                                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                                        while k < ian {
                                                                                                            'port_c_scope_40729: {
                                                                                                                sumH
                                                                                                                    += *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mi as isize))
                                                                                                                        .offset((m * ian + k) as isize)
                                                                                                                        * *Hc.offset((n * ian + k) as isize);
                                                                                                            }
                                                                                                            k += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    *BLAS_H
                                                                                                        .offset(
                                                                                                            (spin * NUM * NUM
                                                                                                                + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                        ) = sumH;
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_40503: {
                                                                                    'port_c_scope_40504: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ian {
                                                                                            'port_c_scope_40623: {
                                                                                                'port_c_scope_40624: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jan {
                                                                                                        'port_c_scope_40628: {
                                                                                                            *Sc.offset((n * ian + m) as isize) = *(*(*(*OLP0
                                                                                                                .offset(Mi as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize);
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                    'port_c_scope_40505: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ino {
                                                                                            'port_c_scope_40509: {
                                                                                                'port_c_scope_40510: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jan {
                                                                                                        'port_c_scope_40514: {
                                                                                                            sumS = 0.0f64;
                                                                                                            'port_c_scope_40516: {
                                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                                while k < ian {
                                                                                                                    'port_c_scope_40556: {
                                                                                                                        sumS
                                                                                                                            += *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mi as isize))
                                                                                                                                .offset((m * ian + k) as isize)
                                                                                                                                * *Sc.offset((n * ian + k) as isize);
                                                                                                                    }
                                                                                                                    k += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            *BLAS_OLP
                                                                                                                .offset(
                                                                                                                    (spin * NUM * NUM
                                                                                                                        + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                        + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                                ) = sumS;
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    } else if *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        < i
                                                                        && *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                            < j
                                                                    {
                                                                        'port_c_scope_39933: {
                                                                            'port_c_scope_39934: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ian {
                                                                                    'port_c_scope_40424: {
                                                                                        'port_c_scope_40425: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jan {
                                                                                                'port_c_scope_40429: {
                                                                                                    *Hc.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_39935: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ino {
                                                                                    'port_c_scope_40331: {
                                                                                        'port_c_scope_40332: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jan {
                                                                                                'port_c_scope_40336: {
                                                                                                    sumH = 0.0f64;
                                                                                                    'port_c_scope_40338: {
                                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                                        while k < ian {
                                                                                                            'port_c_scope_40357: {
                                                                                                                sumH
                                                                                                                    += *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mi as isize))
                                                                                                                        .offset((m * ian + k) as isize)
                                                                                                                        * *Hc.offset((n * ian + k) as isize);
                                                                                                            }
                                                                                                            k += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    *Htmp.offset((m * jan + n) as isize) = sumH;
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            'port_c_scope_39936: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ino {
                                                                                    'port_c_scope_40216: {
                                                                                        'port_c_scope_40217: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n < jno {
                                                                                                'port_c_scope_40221: {
                                                                                                    sumH = 0.0f64;
                                                                                                    'port_c_scope_40223: {
                                                                                                        k = 0 as ::core::ffi::c_int;
                                                                                                        while k < jan {
                                                                                                            'port_c_scope_40264: {
                                                                                                                sumH
                                                                                                                    += *Htmp.offset((m * jan + k) as isize)
                                                                                                                        * *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mj as isize))
                                                                                                                            .offset((n * jan + k) as isize);
                                                                                                            }
                                                                                                            k += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    *BLAS_H
                                                                                                        .offset(
                                                                                                            (spin * NUM * NUM
                                                                                                                + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                        ) = sumH;
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                            if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_39939: {
                                                                                    'port_c_scope_39940: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ian {
                                                                                            'port_c_scope_40156: {
                                                                                                'port_c_scope_40157: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jan {
                                                                                                        'port_c_scope_40161: {
                                                                                                            *Sc.offset((n * ian + m) as isize) = *(*(*(*OLP0
                                                                                                                .offset(Mi as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize);
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                    'port_c_scope_39941: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ino {
                                                                                            'port_c_scope_40062: {
                                                                                                'port_c_scope_40063: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jan {
                                                                                                        'port_c_scope_40067: {
                                                                                                            sumS = 0.0f64;
                                                                                                            'port_c_scope_40069: {
                                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                                while k < ian {
                                                                                                                    'port_c_scope_40088: {
                                                                                                                        sumS
                                                                                                                            += *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mi as isize))
                                                                                                                                .offset((m * ian + k) as isize)
                                                                                                                                * *Sc.offset((n * ian + k) as isize);
                                                                                                                    }
                                                                                                                    k += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            *Stmp.offset((m * jan + n) as isize) = sumS;
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                    'port_c_scope_39942: {
                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                        while m < ino {
                                                                                            'port_c_scope_39946: {
                                                                                                'port_c_scope_39947: {
                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                    while n < jno {
                                                                                                        'port_c_scope_39951: {
                                                                                                            sumS = 0.0f64;
                                                                                                            'port_c_scope_39953: {
                                                                                                                k = 0 as ::core::ffi::c_int;
                                                                                                                while k < jan {
                                                                                                                    'port_c_scope_39994: {
                                                                                                                        sumS
                                                                                                                            += *Stmp.offset((m * jan + k) as isize)
                                                                                                                                * *(*(*CGlobals::LNO_coes.offset(spin as isize)).offset(Mj as isize))
                                                                                                                                    .offset((n * jan + k) as isize);
                                                                                                                    }
                                                                                                                    k += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            *BLAS_OLP
                                                                                                                .offset(
                                                                                                                    (spin * NUM * NUM
                                                                                                                        + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                        + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                                ) = sumS;
                                                                                                        }
                                                                                                        n += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            m += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            } else {
                                                                'port_c_scope_39660: {
                                                                    if i <= *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        && j
                                                                            <= *CGlobals::FNAN_DCLNO
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                    {
                                                                        'port_c_scope_39796: {
                                                                            ni = ian;
                                                                            nj = jan;
                                                                        }
                                                                    } else if i
                                                                        <= *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                        && *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                            < j
                                                                    {
                                                                        'port_c_scope_39799: {
                                                                            ni = ian;
                                                                            nj = jno;
                                                                        }
                                                                    } else if *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        < i
                                                                        && j
                                                                            <= *CGlobals::FNAN_DCLNO
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                    {
                                                                        'port_c_scope_39802: {
                                                                            ni = ino;
                                                                            nj = jan;
                                                                        }
                                                                    } else if *CGlobals::FNAN_DCLNO
                                                                        .offset(Gc_AN as isize)
                                                                        < i
                                                                        && *CGlobals::FNAN_DCLNO
                                                                            .offset(Gc_AN as isize)
                                                                            < j
                                                                    {
                                                                        'port_c_scope_39805: {
                                                                            ni = ino;
                                                                            nj = jno;
                                                                        }
                                                                    }
                                                                    'port_c_scope_39662: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < ni {
                                                                            'port_c_scope_39738: {
                                                                                'port_c_scope_39739: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n < nj {
                                                                                        'port_c_scope_39743: {
                                                                                            *BLAS_H
                                                                                                .offset(
                                                                                                    (spin * NUM * NUM
                                                                                                        + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                        + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                ) = 0.0f64;
                                                                                        }
                                                                                        n += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            m += 1;
                                                                        }
                                                                    }
                                                                    if LNO_recalc_flag
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_39665: {
                                                                            'port_c_scope_39666: {
                                                                                m = 0 as ::core::ffi::c_int;
                                                                                while m < ni {
                                                                                    'port_c_scope_39670: {
                                                                                        'port_c_scope_39671: {
                                                                                            n = 0 as ::core::ffi::c_int;
                                                                                            while n
                                                                                                < nj
                                                                                            {
                                                                                                'port_c_scope_39675: {
                                                                                                    *BLAS_OLP
                                                                                                        .offset(
                                                                                                            (spin * NUM * NUM
                                                                                                                + (Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                                + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                        ) = 0.0f64;
                                                                                                }
                                                                                                n += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    m += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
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
                                spin += 1;
                            }
                        }
                    }
                }
                if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_39475: {
                        if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_39548: {
                                MPI_Bcast(
                                    BLAS_H.offset((NUM * NUM) as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    NUM * NUM,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    0 as ::core::ffi::c_int,
                                    *CGlobals::MPI_CommWD1_DCLNO
                                        .offset(CGlobals::myworld1_DCLNO as isize),
                                );
                                if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                    'port_c_scope_39552: {
                                        MPI_Bcast(
                                            BLAS_OLP.offset((NUM * NUM) as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            NUM * NUM,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            0 as ::core::ffi::c_int,
                                            *CGlobals::MPI_CommWD1_DCLNO
                                                .offset(CGlobals::myworld1_DCLNO as isize),
                                        );
                                    }
                                }
                            }
                        }
                        if CGlobals::myworld2_DCLNO == 0 as ::core::ffi::c_int {
                            'port_c_scope_39479: {
                                MPI_Bcast(
                                    BLAS_H.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    NUM * NUM,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    0 as ::core::ffi::c_int,
                                    *CGlobals::MPI_CommWD2_DCLNO
                                        .offset(CGlobals::myworld2_DCLNO as isize),
                                );
                                if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                    'port_c_scope_39483: {
                                        MPI_Bcast(
                                            BLAS_OLP.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            NUM * NUM,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            0 as ::core::ffi::c_int,
                                            *CGlobals::MPI_CommWD2_DCLNO
                                                .offset(CGlobals::myworld2_DCLNO as isize),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                    spin = CGlobals::myworld2_DCLNO;
                } else {
                    spin = 0 as ::core::ffi::c_int;
                }
                loop {
                    if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_39228: {
                            'port_c_scope_39229: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_39381: {
                                        'port_c_scope_39382: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM {
                                                'port_c_scope_39386: {
                                                    *(*C.offset(i1 as isize)).offset(j1 as isize) =
                                                        *BLAS_OLP.offset(
                                                            (spin * NUM * NUM
                                                                + (j1 - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                + (i1 - 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        );
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            if CGlobals::scf_dclno_threading == 1 as ::core::ffi::c_int {
                                'port_c_scope_39337: {
                                    Eigen_lapack_d(C, ko, NUM, NUM);
                                }
                            } else {
                                'port_c_scope_39338: {
                                    bcast_flag = 1 as ::core::ffi::c_int;
                                    Eigen_PReHH(
                                        *CGlobals::MPI_CommWD2_DCLNO
                                            .offset(CGlobals::myworld2_DCLNO as isize),
                                        C,
                                        ko,
                                        NUM,
                                        NUM,
                                        bcast_flag,
                                    );
                                }
                            }
                            'port_c_scope_39231: {
                                l = 1 as ::core::ffi::c_int;
                                while l <= NUM {
                                    *ko.offset(l as isize) =
                                        1.0f64 / sqrt(fabs(*ko.offset(l as isize)));
                                    l += 1;
                                }
                            }
                            'port_c_scope_39232: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_39236: {
                                        'port_c_scope_39237: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM {
                                                'port_c_scope_39241: {
                                                    *BLAS_OLP.offset(
                                                        (spin * NUM * NUM
                                                            + (j1 - 1 as ::core::ffi::c_int) * NUM
                                                            + (i1 - 1 as ::core::ffi::c_int))
                                                            as isize,
                                                    ) = *(*C.offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        * *ko.offset(j1 as isize);
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                    }
                    ns = *is1.offset(myid2 as isize);
                    ne = *ie1.offset(myid2 as isize);
                    BM = NUM;
                    BN = ne - ns + 1 as ::core::ffi::c_int;
                    BK = NUM;
                    tmp1 = 1.0f64;
                    tmp2 = 0.0f64;
                    if (0 as ::core::ffi::c_int) < BN {
                        'port_c_scope_39090: {
                            dgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut BM,
                                &raw mut BN,
                                &raw mut BK,
                                &raw mut tmp1,
                                BLAS_H.offset((spin * NUM * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BM,
                                BLAS_OLP.offset(
                                    (spin * NUM * NUM + (ns - 1 as ::core::ffi::c_int) * NUM)
                                        as isize,
                                ) as *mut ::core::ffi::c_double,
                                &raw mut BK,
                                &raw mut tmp2,
                                BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BM,
                            );
                        }
                    }
                    ns = *is1.offset(myid2 as isize);
                    ne = *ie1.offset(myid2 as isize);
                    BM = NUM;
                    BN = ne - ns + 1 as ::core::ffi::c_int;
                    BK = NUM;
                    tmp1 = 1.0f64;
                    tmp2 = 0.0f64;
                    if (0 as ::core::ffi::c_int) < BN {
                        'port_c_scope_38975: {
                            dgemm_(
                                b"C\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut BM,
                                &raw mut BN,
                                &raw mut BK,
                                &raw mut tmp1,
                                BLAS_OLP.offset((spin * NUM * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BM,
                                BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BK,
                                &raw mut tmp2,
                                BLAS_H.offset(
                                    (spin * NUM * NUM + (ns - 1 as ::core::ffi::c_int) * NUM)
                                        as isize,
                                ) as *mut ::core::ffi::c_double,
                                &raw mut BM,
                            );
                        }
                    }
                    'port_c_scope_37234: {
                        j1 = ns;
                        while j1 <= ne {
                            'port_c_scope_38914: {
                                'port_c_scope_38915: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= NUM {
                                        'port_c_scope_38919: {
                                            *(*C.offset(j1 as isize)).offset(i1 as isize) = *BLAS_H
                                                .offset(
                                                    (spin * NUM * NUM
                                                        + (j1 - 1 as ::core::ffi::c_int) * NUM
                                                        + i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                );
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            j1 += 1;
                        }
                    }
                    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_38879: {
                            BroadCast_ReMatrix(
                                *CGlobals::MPI_CommWD2_DCLNO
                                    .offset(CGlobals::myworld2_DCLNO as isize),
                                C,
                                NUM,
                                is1,
                                ie1,
                                myid2,
                                numprocs2,
                                stat_send,
                                request_send,
                                request_recv,
                            );
                        }
                    }
                    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_38844: {
                            MPI_Bcast(
                                (*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_int
                                    as *mut ::core::ffi::c_void,
                                1 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                0 as ::core::ffi::c_int,
                                *CGlobals::MPI_CommWD2_DCLNO
                                    .offset(CGlobals::myworld2_DCLNO as isize),
                            );
                        }
                    }
                    if SCF_iter <= 2 as ::core::ffi::c_int {
                        'port_c_scope_38818: {
                            NUM2 = NUM;
                        }
                    } else {
                        'port_c_scope_38819: {
                            NUM2 = *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                + 100 as ::core::ffi::c_int;
                        }
                    }
                    if NUM < NUM2 {
                        NUM2 = NUM;
                    }
                    if numprocs2 <= NUM2 {
                        'port_c_scope_38680: {
                            'port_c_scope_38749: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < numprocs2 {
                                    'port_c_scope_38753: {
                                        *is2.offset(ID as isize) =
                                            NUM2 * ID / numprocs2 + 1 as ::core::ffi::c_int;
                                        *ie2.offset(ID as isize) =
                                            NUM2 * (ID + 1 as ::core::ffi::c_int) / numprocs2;
                                    }
                                    ID += 1;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_38681: {
                            'port_c_scope_38682: {
                                ID = 0 as ::core::ffi::c_int;
                                while ID < NUM2 {
                                    'port_c_scope_38718: {
                                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    }
                                    ID += 1;
                                }
                            }
                            'port_c_scope_38683: {
                                ID = NUM2;
                                while ID < numprocs2 {
                                    'port_c_scope_38687: {
                                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                        *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                    }
                                    ID += 1;
                                }
                            }
                        }
                    }
                    if CGlobals::scf_dclno_threading == 1 as ::core::ffi::c_int {
                        'port_c_scope_38596: {
                            Eigen_lapack_d(C, ko, NUM, NUM2);
                        }
                    } else {
                        'port_c_scope_38597: {
                            bcast_flag = 0 as ::core::ffi::c_int;
                            Eigen_PReHH(
                                *CGlobals::MPI_CommWD2_DCLNO
                                    .offset(CGlobals::myworld2_DCLNO as isize),
                                C,
                                ko,
                                NUM,
                                NUM2,
                                bcast_flag,
                            );
                        }
                    }
                    'port_c_scope_37243: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_38527: {
                                'port_c_scope_38528: {
                                    j1 = *is2.offset(myid2 as isize);
                                    while j1 <= *ie2.offset(myid2 as isize) {
                                        'port_c_scope_38532: {
                                            *BLAS_H.offset(
                                                (spin * NUM * NUM
                                                    + (j1 - 1 as ::core::ffi::c_int) * NUM
                                                    + i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ) = *(*C.offset(i1 as isize)).offset(j1 as isize);
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    ns = *is2.offset(myid2 as isize);
                    ne = *ie2.offset(myid2 as isize);
                    BM = NUM;
                    BN = ne - ns + 1 as ::core::ffi::c_int;
                    BK = NUM;
                    tmp1 = 1.0f64;
                    tmp2 = 0.0f64;
                    if (0 as ::core::ffi::c_int) < BN {
                        'port_c_scope_38388: {
                            dgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut BM,
                                &raw mut BN,
                                &raw mut BK,
                                &raw mut tmp1,
                                BLAS_OLP.offset((spin * NUM * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BM,
                                BLAS_H.offset(
                                    (spin * NUM * NUM + (ns - 1 as ::core::ffi::c_int) * NUM)
                                        as isize,
                                ) as *mut ::core::ffi::c_double,
                                &raw mut BK,
                                &raw mut tmp2,
                                BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                    as *mut ::core::ffi::c_double,
                                &raw mut BM,
                            );
                        }
                    }
                    'port_c_scope_37252: {
                        j1 = ns;
                        while j1 <= ne {
                            'port_c_scope_38334: {
                                'port_c_scope_38335: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= NUM {
                                        'port_c_scope_38339: {
                                            *(*C.offset(j1 as isize)).offset(i1 as isize) = *BLAS_C
                                                .offset(
                                                    ((j1 - 1 as ::core::ffi::c_int) * NUM + i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                );
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            j1 += 1;
                        }
                    }
                    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_38284: {
                            BroadCast_ReMatrix(
                                *CGlobals::MPI_CommWD2_DCLNO
                                    .offset(CGlobals::myworld2_DCLNO as isize),
                                C,
                                NUM,
                                is2,
                                ie2,
                                myid2,
                                numprocs2,
                                stat_send,
                                request_send,
                                request_recv,
                            );
                        }
                    }
                    'port_c_scope_37254: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM2 {
                            'port_c_scope_38222: {
                                'port_c_scope_38223: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_38227: {
                                            *BLAS_H.offset(
                                                (spin * NUM * NUM
                                                    + (j1 - 1 as ::core::ffi::c_int) * NUM
                                                    + (i1 - 1 as ::core::ffi::c_int))
                                                    as isize,
                                            ) = *(*C.offset(i1 as isize)).offset(j1 as isize);
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                        || Eigen_MPI_flag == 1 as ::core::ffi::c_int
                            && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_37340: {
                            'port_c_scope_37341: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM2 {
                                    'port_c_scope_38152: {
                                        *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                            .offset(i1 as isize) = *ko.offset(i1 as isize);
                                    }
                                    i1 += 1;
                                }
                            }
                            Erange = 10.0f64 / 27.2113845f64;
                            i = 1 as ::core::ffi::c_int;
                            ip = 1 as ::core::ffi::c_int;
                            po1 = 0 as ::core::ffi::c_int;
                            loop {
                                'port_c_scope_38089: {
                                    if CGlobals::ChemP - Erange
                                        < *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                            .offset(i as isize)
                                    {
                                        'port_c_scope_38105: {
                                            ip = i;
                                            po1 = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 1;
                                }
                                if !(po1 == 0 as ::core::ffi::c_int && i <= NUM2) {
                                    break;
                                }
                            }
                            *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                            if (TZ / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                - 5 as ::core::ffi::c_int as ::core::ffi::c_double)
                                < *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    as ::core::ffi::c_double
                            {
                                *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize) -=
                                    30 as ::core::ffi::c_int;
                            }
                            if *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                < 1 as ::core::ffi::c_int
                            {
                                *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize) =
                                    1 as ::core::ffi::c_int;
                            }
                            i = 1 as ::core::ffi::c_int;
                            ip = NUM2;
                            po1 = 0 as ::core::ffi::c_int;
                            loop {
                                'port_c_scope_37962: {
                                    if CGlobals::ChemP + Erange
                                        < *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                            .offset(i as isize)
                                    {
                                        'port_c_scope_37979: {
                                            ip = i;
                                            po1 = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 1;
                                }
                                if !(po1 == 0 as ::core::ffi::c_int && i <= NUM2) {
                                    break;
                                }
                            }
                            *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) = ip;
                            if (*(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                as ::core::ffi::c_double)
                                < TZ / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                    + 5 as ::core::ffi::c_int as ::core::ffi::c_double
                            {
                                *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) +=
                                    30 as ::core::ffi::c_int;
                            }
                            if NUM2 < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) {
                                *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) = NUM2;
                            }
                            n2 = *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                + 3 as ::core::ffi::c_int;
                            if n2 < 1 as ::core::ffi::c_int {
                                n2 = 1 as ::core::ffi::c_int;
                            }
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_37361: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_37365: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(h_AN as isize);
                                        'port_c_scope_37370: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_37374: {
                                                    'port_c_scope_37375: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_37379: {
                                                                size_Residues += n2;
                                                                let fresh23 = &raw mut *(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                *fresh23 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(n2 as size_t),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                                *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                                'port_c_scope_37384: {
                                                                    i1 = 1 as ::core::ffi::c_int;
                                                                    while i1
                                                                        < *(*LO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize)
                                                                    {
                                                                        'port_c_scope_37527: {
                                                                            tmp1 = *BLAS_H
                                                                                .offset(
                                                                                    (spin * NUM * NUM
                                                                                        + (1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                            * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                )
                                                                                * *BLAS_H
                                                                                    .offset(
                                                                                        (spin * NUM * NUM
                                                                                            + (Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    );
                                                                            *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize) += tmp1;
                                                                            *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize)
                                                                                += tmp1
                                                                                    * *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                        .offset(i1 as isize);
                                                                        }
                                                                        i1 += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_37385: {
                                                                    i1 = *(*LO_TC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize);
                                                                    while i1
                                                                        <= *(*HO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize)
                                                                    {
                                                                        'port_c_scope_37389: {
                                                                            i2 = i1
                                                                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                + 2 as ::core::ffi::c_int;
                                                                            *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize) = *BLAS_H
                                                                                .offset(
                                                                                    (spin * NUM * NUM
                                                                                        + (1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                            * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                )
                                                                                * *BLAS_H
                                                                                    .offset(
                                                                                        (spin * NUM * NUM
                                                                                            + (Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    );
                                                                        }
                                                                        i1 += 1;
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
                                    h_AN += 1;
                                }
                            }
                        }
                    }
                    if !(Spin_MPI_flag == 0 as ::core::ffi::c_int
                        && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                        && spin == 0 as ::core::ffi::c_int)
                    {
                        break;
                    }
                    spin = 1 as ::core::ffi::c_int;
                }
                if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                    || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_37262: {
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 0 as ::core::ffi::c_int;
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 1 as ::core::ffi::c_int;
    }
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(mode, b"full\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_33444: {
            if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                spin = CGlobals::myworld2_DCLNO;
            } else {
                spin = 0 as ::core::ffi::c_int;
            }
            loop {
                'port_c_scope_36729: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_36733: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_36738: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 < *Msize.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
                                    'port_c_scope_37043: {
                                        *(*(*PDOS_DC.offset(spin as isize))
                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                        .offset(i1 as isize) = 0.0f64;
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_36739: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_36761: {
                                        'port_c_scope_36762: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_36766: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_36770: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_36774: {
                                                                tmp1 = *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                *(*(*PDOS_DC
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) * tmp1;
                                                                *(*(*PDOS_DC
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) * tmp1;
                                                                'port_c_scope_36778: {
                                                                    i1 = *(*LO_TC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize);
                                                                    while i1
                                                                        <= *(*HO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize)
                                                                    {
                                                                        'port_c_scope_36782: {
                                                                            i2 = i1
                                                                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                + 2 as ::core::ffi::c_int;
                                                                            *(*(*PDOS_DC.offset(spin as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i2 as isize)
                                                                                += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i2 as isize) * tmp1;
                                                                        }
                                                                        i1 += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
                if !(Spin_MPI_flag == 0 as ::core::ffi::c_int
                    && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                    && spin == 0 as ::core::ffi::c_int)
                {
                    break;
                }
                spin = 1 as ::core::ffi::c_int;
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            Dnum = 100.0f64;
            if SCF_iter <= 2 as ::core::ffi::c_int {
                'port_c_scope_36660: {
                    ChemP_MIN = -10.0f64;
                    ChemP_MAX = 10.0f64;
                }
            } else {
                'port_c_scope_36661: {
                    ChemP_MIN = CGlobals::ChemP - 5.0f64;
                    ChemP_MAX = CGlobals::ChemP + 5.0f64;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                spin_degeneracy = 2.0f64;
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                spin_degeneracy = 1.0f64;
            }
            loop {
                'port_c_scope_36267: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    My_Num_State = 0.0f64;
                    if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                        spin = CGlobals::myworld2_DCLNO;
                    } else {
                        spin = 0 as ::core::ffi::c_int;
                    }
                    loop {
                        'port_c_scope_36388: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_36392: {
                                    dtime(&raw mut Stime_atom);
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    My_Num_State += spin_degeneracy
                                        * *(*(*PDOS_DC.offset(spin as isize))
                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    'port_c_scope_36396: {
                                        i = *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize);
                                        while i
                                            <= *(*HO_TC.offset(spin as isize))
                                                .offset(Mc_AN as isize)
                                        {
                                            'port_c_scope_36418: {
                                                i1 = i - *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    + 2 as ::core::ffi::c_int;
                                                x = (*(*(*EVal.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i as isize)
                                                    - CGlobals::ChemP)
                                                    * CGlobals::Beta;
                                                if x <= -max_x {
                                                    x = -max_x;
                                                }
                                                if max_x <= x {
                                                    x = max_x;
                                                }
                                                ex = exp(x);
                                                ex1 = 1.0f64 + ex;
                                                coe = spin_degeneracy
                                                    * *(*(*PDOS_DC.offset(spin as isize)).offset(
                                                        (Mc_AN - 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                    .offset(i1 as isize);
                                                My_Num_State += coe / ex1;
                                            }
                                            i += 1;
                                        }
                                    }
                                    dtime(&raw mut Etime_atom);
                                    *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                        Etime_atom - Stime_atom;
                                }
                                Mc_AN += 1;
                            }
                        }
                        if !(Spin_MPI_flag == 0 as ::core::ffi::c_int
                            && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                            && spin == 0 as ::core::ffi::c_int)
                        {
                            break;
                        }
                        spin = 1 as ::core::ffi::c_int;
                    }
                    MPI_Allreduce(
                        &raw mut My_Num_State as *const ::core::ffi::c_void,
                        &raw mut Num_State as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                        CGlobals::mpi_comm_level1,
                    );
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-12f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    if myid0 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_36293: {
                            printf(
                                b"loopN=%2d ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                loopN,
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
            My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
            if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                spin = CGlobals::myworld2_DCLNO;
            } else {
                spin = 0 as ::core::ffi::c_int;
            }
            loop {
                'port_c_scope_35984: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_35988: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            My_Eele0[spin as usize] += *(*(*PDOS_DC.offset(spin as isize))
                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                            'port_c_scope_35992: {
                                i = *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize);
                                while i <= *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) {
                                    'port_c_scope_36014: {
                                        i1 = i - *(*LO_TC.offset(spin as isize))
                                            .offset(Mc_AN as isize)
                                            + 2 as ::core::ffi::c_int;
                                        x = (*(*(*EVal.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(i as isize)
                                            - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                        if x <= -max_x {
                                            x = -max_x;
                                        }
                                        if max_x <= x {
                                            x = max_x;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        My_Eele0[spin as usize] += FermiF
                                            * *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(i as isize)
                                            * *(*(*PDOS_DC.offset(spin as isize)).offset(
                                                (Mc_AN - 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(i1 as isize);
                                    }
                                    i += 1;
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
                if !(Spin_MPI_flag == 0 as ::core::ffi::c_int
                    && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                    && spin == 0 as ::core::ffi::c_int)
                {
                    break;
                }
                spin = 1 as ::core::ffi::c_int;
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            'port_c_scope_34314: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_35930: {
                        MPI_Allreduce(
                            (&raw mut My_Eele0 as *mut ::core::ffi::c_double).offset(spin as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            Eele0.offset(spin as isize) as *mut ::core::ffi::c_double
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
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_35912: {
                    *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele0.offset(0 as ::core::ffi::c_int as isize);
                }
            }
            if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                spin = CGlobals::myworld2_DCLNO;
            } else {
                spin = 0 as ::core::ffi::c_int;
            }
            loop {
                'port_c_scope_35349: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_35353: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_35358: {
                                i1 = *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize);
                                while i1 <= *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize) {
                                    'port_c_scope_35728: {
                                        x = (*(*(*EVal.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(i1 as isize)
                                            - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                        if x <= -max_x {
                                            x = -max_x;
                                        }
                                        if max_x <= x {
                                            x = max_x;
                                        }
                                        *BLAS_C.offset(i1 as isize) = 1.0f64 / (1.0f64 + exp(x));
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_35359: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_35383: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_35387: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_35391: {
                                                    'port_c_scope_35392: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_35396: {
                                                                sum1 = *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                sum2 = *(*(*(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                'port_c_scope_35399: {
                                                                    i1 = *(*LO_TC
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize);
                                                                    while i1
                                                                        <= *(*HO_TC
                                                                            .offset(spin as isize))
                                                                        .offset(Mc_AN as isize)
                                                                    {
                                                                        'port_c_scope_35501: {
                                                                            i2 = i1
                                                                                - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                                                                + 2 as ::core::ffi::c_int;
                                                                            tmp1 = *BLAS_C.offset(i1 as isize)
                                                                                * *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i2 as isize);
                                                                            sum1 += tmp1;
                                                                            sum2
                                                                                += tmp1
                                                                                    * *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                        .offset(i1 as isize);
                                                                        }
                                                                        i1 += 1;
                                                                    }
                                                                }
                                                                if Spin_MPI_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                    && spin
                                                                        == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_35402: {
                                                                        *(*(*CDM_1.offset(
                                                                            h_AN as isize,
                                                                        ))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = sum1;
                                                                        *(*(*EDM_1.offset(
                                                                            h_AN as isize,
                                                                        ))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = sum2;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_35403: {
                                                                        *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = sum1;
                                                                        *(*(*(*(*EDM.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = sum2;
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
                                    h_AN += 1;
                                }
                            }
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
                if !(Spin_MPI_flag == 0 as ::core::ffi::c_int
                    && CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                    && spin == 0 as ::core::ffi::c_int)
                {
                    break;
                }
                spin = 1 as ::core::ffi::c_int;
            }
            if Spin_MPI_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_34671: {
                    if CGlobals::myworld2_DCLNO == 1 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_34703: {
                            size1 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_35045: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_35252: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        size1 += tno1 * tno2;
                                    }
                                    h_AN += 1;
                                }
                            }
                            tmp_array = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(size1 as size_t)
                                    .wrapping_mul(2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            size1 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_35052: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_35087: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_35091: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_35095: {
                                                    'port_c_scope_35096: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_35100: {
                                                                *tmp_array.offset(size1 as isize) =
                                                                    *(*(*CDM_1
                                                                        .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                size1 += 1;
                                                                *tmp_array.offset(size1 as isize) =
                                                                    *(*(*EDM_1
                                                                        .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                size1 += 1;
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
                            MPI_Isend(
                                tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *const ::core::ffi::c_void,
                                size1,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                0 as ::core::ffi::c_int,
                                tag,
                                *CGlobals::MPI_CommWD1_DCLNO
                                    .offset(CGlobals::myworld1_DCLNO as isize),
                                &raw mut request,
                            );
                        }
                    } else if CGlobals::myworld2_DCLNO == 0 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_34706: {
                            size2 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_34712: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_34950: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        size2 += tno1 * tno2;
                                    }
                                    h_AN += 1;
                                }
                            }
                            tmp_array2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(size2 as size_t)
                                    .wrapping_mul(2 as size_t),
                            )
                                as *mut ::core::ffi::c_double;
                            MPI_Recv(
                                tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                size2 * 2 as ::core::ffi::c_int,
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                *CGlobals::Comm_World_StartID2_DCLNO
                                    .offset(1 as ::core::ffi::c_int as isize),
                                tag,
                                *CGlobals::MPI_CommWD1_DCLNO
                                    .offset(CGlobals::myworld1_DCLNO as isize),
                                &raw mut stat,
                            );
                            size2 = 0 as ::core::ffi::c_int;
                            Mc_AN = 1 as ::core::ffi::c_int;
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_34720: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_34732: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_34736: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_34740: {
                                                    'port_c_scope_34741: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_34745: {
                                                                *(*(*(*(*CDM.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *tmp_array2
                                                                    .offset(size2 as isize);
                                                                size2 += 1;
                                                                *(*(*(*(*EDM.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *tmp_array2
                                                                    .offset(size2 as isize);
                                                                size2 += 1;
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
                            free(tmp_array2 as *mut ::core::ffi::c_void);
                        }
                    }
                    if CGlobals::myworld2_DCLNO == 1 as ::core::ffi::c_int
                        && myid2 == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_34675: {
                            MPI_Wait(&raw mut request, &raw mut stat);
                            free(tmp_array as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
                CGlobals::Matomnum = 0 as ::core::ffi::c_int;
            }
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_34325: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_34463: {
                        'port_c_scope_34464: {
                            MA_AN = 1 as ::core::ffi::c_int;
                            while MA_AN <= CGlobals::Matomnum {
                                'port_c_scope_34468: {
                                    GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_34472: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_34476: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(j as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_34480: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < tnoA {
                                                        'port_c_scope_34484: {
                                                            'port_c_scope_34485: {
                                                                l = 0 as ::core::ffi::c_int;
                                                                while l < tnoB {
                                                                    'port_c_scope_34489: {
                                                                        My_Eele1[spin as usize]
                                                                            += *(*(*(*(*CDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(spin as isize))
                                                                                    .offset(MA_AN as isize))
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
            MPI_Barrier(CGlobals::mpi_comm_level1);
            'port_c_scope_34327: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_34410: {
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
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_34392: {
                    *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele1.offset(0 as ::core::ffi::c_int as isize);
                }
            }
            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_34350: {
                    printf(
                        b"Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele0.offset(1 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_33447: {
            if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
            {
                'port_c_scope_33450: {
                    Save_DOS_Col(Residues, OLP0, EVal, LO_TC, HO_TC);
                }
            }
        }
    }
    if firsttime != 0 {
        'port_c_scope_33372: {
            PrintMemory(
                b"Divide_Conquer_LNO: Residues\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_Residues as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        CGlobals::Matomnum = 1 as ::core::ffi::c_int;
    }
    free(MP as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(Sc as *mut ::core::ffi::c_void);
    free(Hc as *mut ::core::ffi::c_void);
    free(Stmp as *mut ::core::ffi::c_void);
    free(Htmp as *mut ::core::ffi::c_void);
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
    free(Msize as *mut ::core::ffi::c_void);
    free(BLAS_H as *mut ::core::ffi::c_void);
    free(BLAS_C as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_32513: {
        i = 0 as ::core::ffi::c_int;
        while i < Max_Msize + 2 as ::core::ffi::c_int {
            'port_c_scope_33199: {
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_32515: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33141: {
                'port_c_scope_33142: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_33157: {
                            free(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*EVal.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    if Eigen_MPI_flag == 0 as ::core::ffi::c_int
        || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
    {
        'port_c_scope_32864: {
            'port_c_scope_32865: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_32877: {
                        'port_c_scope_32878: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum {
                                'port_c_scope_32893: {
                                    Gc_AN = *CGlobals::M2G
                                        .offset((Mc_AN + 1 as ::core::ffi::c_int) as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_32897: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_32916: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_32920: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_32943: {
                                                            if Spin_MPI_flag
                                                                == 0 as ::core::ffi::c_int
                                                                || Spin_MPI_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                    && spin
                                                                        == CGlobals::myworld2_DCLNO
                                                            {
                                                                'port_c_scope_32969: {
                                                                    'port_c_scope_32970: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_32974: {
                                                                                free(
                                                                                    *(*(*(*(*Residues.offset(spin as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*Residues
                                                                    .offset(spin as isize))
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
                                                    *(*(*Residues.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(Residues as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_32518: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_32814: {
                'port_c_scope_32815: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum {
                        'port_c_scope_32831: {
                            free(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*PDOS_DC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    if Spin_MPI_flag == 1 as ::core::ffi::c_int
        && CGlobals::myworld2_DCLNO == 1 as ::core::ffi::c_int
    {
        'port_c_scope_32564: {
            Mc_AN = 1 as ::core::ffi::c_int;
            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            'port_c_scope_32569: {
                h_AN = 0 as ::core::ffi::c_int;
                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                    'port_c_scope_32683: {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                        'port_c_scope_32687: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_32702: {
                                    free(*(*CDM_1.offset(h_AN as isize)).offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(*CDM_1.offset(h_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    h_AN += 1;
                }
            }
            free(CDM_1 as *mut ::core::ffi::c_void);
            'port_c_scope_32571: {
                h_AN = 0 as ::core::ffi::c_int;
                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                    'port_c_scope_32583: {
                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                        wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                        tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                        'port_c_scope_32587: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_32603: {
                                    free(*(*EDM_1.offset(h_AN as isize)).offset(i as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(*EDM_1.offset(h_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    h_AN += 1;
                }
            }
            free(EDM_1 as *mut ::core::ffi::c_void);
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 0 as ::core::ffi::c_int;
    }
    if SCF_iter == 2 as ::core::ffi::c_int {
        firsttime = 0 as ::core::ffi::c_int;
    }
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn DC_NonCol(
    mut mode: *mut ::core::ffi::c_char,
    mut MD_iter: ::core::ffi::c_int,
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUMH: ::core::ffi::c_int = 0;
    let mut NUM2: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    static mut BLAS_allocate_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut BLAS_OLP: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    let mut BLAS_H: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut BLAS_C: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut LNO_recalc_flag: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut Mi: ::core::ffi::c_int = 0;
    let mut Mj: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut po1: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut ne: ::core::ffi::c_int = 0;
    let mut BM: ::core::ffi::c_int = 0;
    let mut BN: ::core::ffi::c_int = 0;
    let mut BK: ::core::ffi::c_int = 0;
    let mut ni: ::core::ffi::c_int = 0;
    let mut nj: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut iwan: ::core::ffi::c_int = 0;
    let mut jwan: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ino: ::core::ffi::c_int = 0;
    let mut jno: ::core::ffi::c_int = 0;
    let mut size_Residues: ::core::ffi::c_int = 0;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumS: ::core::ffi::c_double = 0.;
    let mut sumH: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut My_Num_State_1d: ::core::ffi::c_double = 0.;
    let mut Num_State_1d: ::core::ffi::c_double = 0.;
    let mut My_Num_State_2d: ::core::ffi::c_double = 0.;
    let mut Num_State_2d: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut ex: ::core::ffi::c_double = 0.;
    let mut ex1: ::core::ffi::c_double = 0.;
    let mut coe: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut Erange: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut Sc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stmp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc00r: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc11r: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc01r: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc00i: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc11i: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc01i: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc00r_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc11r_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc01r_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc00i_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc11i_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hc01i_tmp: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EVal: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut sumH00r: ::core::ffi::c_double = 0.;
    let mut sumH00i: ::core::ffi::c_double = 0.;
    let mut sumH11r: ::core::ffi::c_double = 0.;
    let mut sumH11i: ::core::ffi::c_double = 0.;
    let mut sumH01r: ::core::ffi::c_double = 0.;
    let mut sumH01i: ::core::ffi::c_double = 0.;
    let mut Residues: *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
    let mut PDOS_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Max_Msize: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_iHNL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_iHNL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    static mut LO_HO_allocate_flag: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut LO_TC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut HO_TC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut myid2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut time7: ::core::ffi::c_double = 0.;
    let mut time8: ::core::ffi::c_double = 0.;
    let mut Eigen_MPI_flag: ::core::ffi::c_int = 0;
    let mut bcast_flag: ::core::ffi::c_int = 0;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum4: ::core::ffi::c_double = 0.;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1s: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid0);
    size_Residues = 0 as ::core::ffi::c_int;
    dtime(&raw mut TStime);
    if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_32211: {
            free(LO_TC as *mut ::core::ffi::c_void);
            free(HO_TC as *mut ::core::ffi::c_void);
            LO_HO_allocate_flag = 0 as ::core::ffi::c_int;
            free(BLAS_OLP as *mut ::core::ffi::c_void);
            BLAS_allocate_flag = 0 as ::core::ffi::c_int;
            return 0.0f64;
        }
    }
    My_TZ = 0.0f64;
    'port_c_scope_10482: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_32171: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    LNO_recalc_flag = 1 as ::core::ffi::c_int;
    if LNO_recalc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_32112: {
            time0 = LNO(mode, SCF_iter, OLP0, Hks, CDM);
        }
    }
    if CGlobals::atomnum <= numprocs0 {
        'port_c_scope_32032: {
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
                &raw mut numprocs1,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
                &raw mut myid1,
            );
            MPI_Comm_size(
                *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                &raw mut numprocs2,
            );
            MPI_Comm_rank(
                *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                &raw mut myid2,
            );
            Eigen_MPI_flag = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_32033: {
            numprocs1 = 1 as ::core::ffi::c_int;
            myid1 = 0 as ::core::ffi::c_int;
            numprocs2 = 1 as ::core::ffi::c_int;
            myid2 = 0 as ::core::ffi::c_int;
            Eigen_MPI_flag = 0 as ::core::ffi::c_int;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_31995: {
            CGlobals::Matomnum = 1 as ::core::ffi::c_int;
            MPI_Bcast(
                CGlobals::M2G.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int
                    as *mut ::core::ffi::c_void,
                CGlobals::Matomnum + 1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
            );
        }
    }
    if LO_HO_allocate_flag == 1 as ::core::ffi::c_int && SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_31967: {
            free(LO_TC as *mut ::core::ffi::c_void);
            free(HO_TC as *mut ::core::ffi::c_void);
            LO_HO_allocate_flag = 0 as ::core::ffi::c_int;
        }
    }
    if LO_HO_allocate_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_31926: {
            LO_TC = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            HO_TC = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            LO_HO_allocate_flag = 1 as ::core::ffi::c_int;
        }
    }
    Sc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc00r = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc11r = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc01r = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc00i = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc11i = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc01i = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc00r_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc11r_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc01r_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc00i_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc11i_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Hc01i_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Stmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_iHNL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_iHNL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Max_Msize = 0 as ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10515: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_31303: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_31346: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        *CGlobals::FNAN_DCLNO.offset(0 as ::core::ffi::c_int as isize) =
                            1 as ::core::ffi::c_int;
                        *CGlobals::SNAN_DCLNO.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        n2 = 1 as ::core::ffi::c_int;
                        *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_31347: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Anum = 1 as ::core::ffi::c_int;
                        'port_c_scope_31350: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) {
                                'port_c_scope_31435: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_31351: {
                            i = *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                + 1 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                            {
                                'port_c_scope_31381: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    Anum += *CGlobals::LNO_Num.offset(Gi as isize);
                                }
                                i += 1;
                            }
                        }
                        NUM = 2 as ::core::ffi::c_int * (Anum - 1 as ::core::ffi::c_int);
                        *Msize.offset(Mc_AN as isize) = NUM;
                        n2 = NUM + 3 as ::core::ffi::c_int;
                    }
                }
                if Max_Msize < *Msize.offset(Mc_AN as isize) {
                    Max_Msize = *Msize.offset(Mc_AN as isize);
                }
                m_size += n2;
                let fresh0 = &raw mut *EVal.offset(Mc_AN as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Mc_AN += 1;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_31272: {
            MPI_Bcast(
                &raw mut Max_Msize as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
            );
        }
    }
    if BLAS_allocate_flag == 1 as ::core::ffi::c_int && LNO_recalc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_31251: {
            free(BLAS_OLP as *mut ::core::ffi::c_void);
            BLAS_allocate_flag = 0 as ::core::ffi::c_int;
        }
    }
    if BLAS_allocate_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_31224: {
            BLAS_OLP = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(Max_Msize as size_t)
                    .wrapping_mul(Max_Msize as size_t),
            ) as *mut dcomplex;
            BLAS_allocate_flag = 1 as ::core::ffi::c_int;
        }
    }
    BLAS_H = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(Max_Msize as size_t)
            .wrapping_mul(Max_Msize as size_t),
    ) as *mut dcomplex;
    BLAS_C = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(Max_Msize as size_t)
            .wrapping_mul(Max_Msize as size_t),
    ) as *mut dcomplex;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_10523: {
        i = 0 as ::core::ffi::c_int;
        while i < Max_Msize + 2 as ::core::ffi::c_int {
            'port_c_scope_31134: {
                let fresh1 = &raw mut *C.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_30999: {
            PrintMemory(
                b"Divide_Conquer_LNO: EVal\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: ko\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: C\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    .wrapping_mul((Max_Msize + 2 as ::core::ffi::c_int) as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_OLP\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_H\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Divide_Conquer_LNO: BLAS_C\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(Max_Msize as usize)
                    .wrapping_mul(Max_Msize as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_30958: {
            'port_c_scope_30959: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_30963: {
                        printf(
                            b"<DC> myid0=%i Mc_AN=%2d Gc_AN=%2d Msize=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid0,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    if Eigen_MPI_flag == 0 as ::core::ffi::c_int
        || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
    {
        'port_c_scope_30708: {
            Residues = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut *mut *mut *mut *mut dcomplex;
            'port_c_scope_30710: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 3 as ::core::ffi::c_int {
                    'port_c_scope_30714: {
                        let fresh2 = &raw mut *Residues.offset(spin as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(CGlobals::Matomnum as size_t),
                        ) as *mut *mut *mut *mut *mut dcomplex;
                        'port_c_scope_30716: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum {
                                'port_c_scope_30720: {
                                    Gc_AN = *CGlobals::M2G
                                        .offset((Mc_AN + 1 as ::core::ffi::c_int) as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    n2 = *Msize.offset((Mc_AN + 1 as ::core::ffi::c_int) as isize)
                                        + 2 as ::core::ffi::c_int;
                                    let fresh3 = &raw mut *(*Residues.offset(spin as isize))
                                        .offset(Mc_AN as isize);
                                    *fresh3 = malloc(
                                        (::core::mem::size_of::<*mut *mut *mut dcomplex>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut *mut dcomplex;
                                    'port_c_scope_30726: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_30730: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                let fresh4 = &raw mut *(*(*Residues
                                                    .offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh4 = malloc(
                                                    (::core::mem::size_of::<*mut *mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(tno1 as size_t),
                                                )
                                                    as *mut *mut *mut dcomplex;
                                                'port_c_scope_30735: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_30739: {
                                                            let fresh5 =
                                                                &raw mut *(*(*(*Residues
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize);
                                                            *fresh5 =
                                                                malloc(
                                                                    (::core::mem::size_of::<
                                                                        *mut dcomplex,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            tno2 as size_t,
                                                                        ),
                                                                )
                                                                    as *mut *mut dcomplex;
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
                    spin += 1;
                }
            }
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Matomnum as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10530: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum {
            'port_c_scope_30636: {
                n2 = *Msize.offset((Mc_AN + 1 as ::core::ffi::c_int) as isize)
                    + 3 as ::core::ffi::c_int;
                m_size += n2;
                let fresh6 = &raw mut *PDOS_DC.offset(Mc_AN as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Mc_AN += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_30612: {
            PrintMemory(
                b"Divide_Conquer_LNO: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(m_size as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    'port_c_scope_10532: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs0 {
            'port_c_scope_30263: {
                IDS = (myid0 + ID) % numprocs0;
                IDR = (myid0 - ID + numprocs0) % numprocs0;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_30268: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_30373: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_30384: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_30420: {
                                            'port_c_scope_30421: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_30425: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_30430: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_30434: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    size1 += tno1 * tno2;
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                *Snd_H_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_30374: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_30315: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_30316: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_30269: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10534: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs0 {
            'port_c_scope_29614: {
                IDS = (myid0 + ID) % numprocs0;
                IDR = (myid0 - ID + numprocs0) % numprocs0;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_29619: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_29943: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                if firsttime != 0 {
                                    'port_c_scope_30167: {
                                        PrintMemory(
                                            b"Divide_Conquer_LNO: tmp_array\0" as *const u8
                                                as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as usize)
                                                .wrapping_mul(size1 as usize)
                                                as ::core::ffi::c_long,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                        );
                                    }
                                }
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_29948: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_29979: {
                                            'port_c_scope_29980: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_29984: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_29989: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_29993: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_29997: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_30001: {
                                                                                'port_c_scope_30002: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_30006: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
                                                                                                .offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_29656: {
                                size2 = *Rcv_H_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                if firsttime != 0 {
                                    'port_c_scope_29888: {
                                        PrintMemory(
                                            b"Divide_Conquer_LNO: tmp_array2\0" as *const u8
                                                as *const ::core::ffi::c_char
                                                as *mut ::core::ffi::c_char,
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as usize)
                                                .wrapping_mul(size2 as usize)
                                                as ::core::ffi::c_long,
                                            ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                        );
                                    }
                                }
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_29662: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_29673: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_29675: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_29679: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_29684: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_29688: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_29692: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_29696: {
                                                                                'port_c_scope_29697: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_29701: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_29624: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    if CGlobals::SO_switch == 1 as ::core::ffi::c_int
        || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_28597: {
            'port_c_scope_28598: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_29216: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_29221: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29326: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_29337: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_29373: {
                                                    'port_c_scope_29374: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_29378: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_29383: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_29387: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_29391: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_29395: {
                                                                                        'port_c_scope_29396: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_29400: {
                                                                                                    size1 += 1;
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
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                so += 1;
                                            }
                                        }
                                        *Snd_iHNL_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_29327: {
                                        *Snd_iHNL_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29268: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_iHNL_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_29269: {
                                        *Rcv_iHNL_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_29222: {
                                *Snd_iHNL_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_iHNL_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_28600: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_28604: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_28609: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28915: {
                                        size1 = *Snd_iHNL_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_28919: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_28950: {
                                                    'port_c_scope_28951: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_28955: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_28960: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_28964: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_28968: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_28972: {
                                                                                        'port_c_scope_28973: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_28977: {
                                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*ImNL
                                                                                                        .offset(so as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(j as isize);
                                                                                                    num += 1;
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
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                so += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28646: {
                                        size2 = *Rcv_iHNL_Size.offset(IDR as isize);
                                        tmp_array2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_28651: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_28662: {
                                                    Mc_AN = *CGlobals::S_TopMAN
                                                        .offset(IDR as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_28664: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Rcv_Num
                                                            .offset(IDR as isize)
                                                            + *CGlobals::S_Rcv_Num
                                                                .offset(IDR as isize)
                                                        {
                                                            'port_c_scope_28668: {
                                                                Mc_AN += 1;
                                                                Gc_AN = *(*CGlobals::Rcv_GAN
                                                                    .offset(IDR as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_28673: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_28677: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_28681: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_28685: {
                                                                                        'port_c_scope_28686: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_28690: {
                                                                                                    *(*(*(*(*ImNL.offset(so as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                                    num += 1;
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
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                so += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28614: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        free(tmp_array as *mut ::core::ffi::c_void);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_27634: {
            'port_c_scope_27635: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_28237: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_28242: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28347: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_28358: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_28394: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_28399: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_28403: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_28407: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_28411: {
                                                                            'port_c_scope_28412: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_28416: {
                                                                                        size1 += 1;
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
                                                n += 1;
                                            }
                                        }
                                        *Snd_S_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_28348: {
                                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28289: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_S_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_28290: {
                                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_28243: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_27637: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs0 {
                    'port_c_scope_27641: {
                        IDS = (myid0 + ID) % numprocs0;
                        IDR = (myid0 - ID + numprocs0) % numprocs0;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_27646: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_27951: {
                                        size1 = *Snd_S_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_27955: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_27988: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_27993: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_27997: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_28001: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_28005: {
                                                                            'port_c_scope_28006: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_28010: {
                                                                                        *tmp_array.offset(num as isize) = *(*(*(*OLP0
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_27690: {
                                        size2 = *Rcv_S_Size.offset(IDR as isize);
                                        tmp_array2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_27696: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_27708: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_27713: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_27717: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_27721: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_27725: {
                                                                            'port_c_scope_27726: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_27730: {
                                                                                        *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                        num += 1;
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
                                                n += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_27651: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        free(tmp_array as *mut ::core::ffi::c_void);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs2 as size_t),
    ) as *mut ::core::ffi::c_int;
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs2 as size_t))
            as *mut MPI_Request;
    'port_c_scope_10544: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16084: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                Anum = 1 as ::core::ffi::c_int;
                'port_c_scope_16090: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) {
                        'port_c_scope_27463: {
                            *MP.offset(i as isize) = Anum;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                            Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_16091: {
                    i = *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                            + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                    {
                        'port_c_scope_27399: {
                            *MP.offset(i as isize) = Anum;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            Anum += *CGlobals::LNO_Num.offset(Gi as isize);
                        }
                        i += 1;
                    }
                }
                NUM = 2 as ::core::ffi::c_int * (Anum - 1 as ::core::ffi::c_int);
                NUMH = Anum - 1 as ::core::ffi::c_int;
                n2 = NUM + 3 as ::core::ffi::c_int;
                if numprocs2 <= NUM {
                    'port_c_scope_27249: {
                        'port_c_scope_27317: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                'port_c_scope_27321: {
                                    *is1.offset(ID as isize) =
                                        NUM * ID / numprocs2 + 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) =
                                        NUM * (ID + 1 as ::core::ffi::c_int) / numprocs2;
                                }
                                ID += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_27250: {
                        'port_c_scope_27251: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < NUM {
                                'port_c_scope_27286: {
                                    *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_27252: {
                            ID = NUM;
                            while ID < numprocs2 {
                                'port_c_scope_27256: {
                                    *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                    || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_19991: {
                        'port_c_scope_19992: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                            {
                                'port_c_scope_19996: {
                                    ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    iwan = *CGlobals::WhatSpecies.offset(ig as isize);
                                    ian = *CGlobals::Spe_Total_CNO.offset(iwan as isize);
                                    ino = *CGlobals::LNO_Num.offset(ig as isize);
                                    Anum = *MP.offset(i as isize);
                                    Mi = *CGlobals::S_G2M.offset(ig as isize);
                                    'port_c_scope_20003: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j
                                            <= *CGlobals::FNAN_DCLNO.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN_DCLNO.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_20007: {
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize);
                                                jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(j as isize);
                                                jwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                                jan =
                                                    *CGlobals::Spe_Total_CNO.offset(jwan as isize);
                                                jno = *CGlobals::LNO_Num.offset(jg as isize);
                                                Bnum = *MP.offset(j as isize);
                                                Mj = *CGlobals::S_G2M.offset(jg as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_20017: {
                                                        if i <= *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            && j <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_20506: {
                                                                if CGlobals::SO_switch
                                                                    == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Hub_U_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Constraint_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCO_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_26159: {
                                                                        'port_c_scope_26624: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_26628: {
                                                                                    'port_c_scope_26629: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_26633: {
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_26160: {
                                                                        'port_c_scope_26161: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_26165: {
                                                                                    'port_c_scope_26166: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_26170: {
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize)
                                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                if LNO_recalc_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_26057: {
                                                                        'port_c_scope_26058: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_26062: {
                                                                                    'port_c_scope_26063: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_26067: {
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = *(*(*(*OLP0.offset(Mi as isize)).offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else if i
                                                            <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                            && *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                                < j
                                                        {
                                                            'port_c_scope_20509: {
                                                                if CGlobals::SO_switch
                                                                    == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Hub_U_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Constraint_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCO_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_24830: {
                                                                        'port_c_scope_25483: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_25487: {
                                                                                    'port_c_scope_25488: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_25492: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_25497: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_25800: {
                                                                                                            sumH00r
                                                                                                                += *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_24831: {
                                                                        'port_c_scope_24832: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_24836: {
                                                                                    'port_c_scope_24837: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_24841: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH00i = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH11i = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_24848: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_25153: {
                                                                                                            sumH00r
                                                                                                                += *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH00i
                                                                                                                += *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11i
                                                                                                                += *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01i
                                                                                                                += (*(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mi as isize))
                                                                                                                        .offset(kl as isize))
                                                                                                                        .offset(m as isize))
                                                                                                                        .offset(k as isize))
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH00i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH11i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                if LNO_recalc_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_24686: {
                                                                        'port_c_scope_24687: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_24691: {
                                                                                    'port_c_scope_24692: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_24696: {
                                                                                                sumS = 0.0f64;
                                                                                                'port_c_scope_24698: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_24757: {
                                                                                                            sumS
                                                                                                                += *(*(*(*OLP0.offset(Mi as isize)).offset(kl as isize))
                                                                                                                    .offset(m as isize))
                                                                                                                    .offset(k as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumS;
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else if *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            < i
                                                            && j <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_20512: {
                                                                if CGlobals::SO_switch
                                                                    == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Hub_U_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Constraint_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCO_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_23158: {
                                                                        'port_c_scope_23986: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_24484: {
                                                                                    'port_c_scope_24485: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_24489: {
                                                                                                *Hc00r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01i.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_23987: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_23991: {
                                                                                    'port_c_scope_23992: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_23996: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_24001: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_24304: {
                                                                                                            sumH00r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00r.offset((n * ian + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11r.offset((n * ian + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01r.offset((n * ian + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01i.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23159: {
                                                                        'port_c_scope_23160: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_23738: {
                                                                                    'port_c_scope_23739: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_23743: {
                                                                                                *Hc00r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc00i.offset((n * ian + m) as isize) = *(*(*(*(*ImNL
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11i.offset((n * ian + m) as isize) = *(*(*(*(*ImNL
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01i.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize)
                                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_23161: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_23165: {
                                                                                    'port_c_scope_23166: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_23170: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH00i = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH11i = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_23177: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_23482: {
                                                                                                            sumH00r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00r.offset((n * ian + k) as isize);
                                                                                                            sumH00i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00i.offset((n * ian + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11r.offset((n * ian + k) as isize);
                                                                                                            sumH11i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11i.offset((n * ian + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01r.offset((n * ian + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01i.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH00i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH11i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                if LNO_recalc_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_22963: {
                                                                        'port_c_scope_22964: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_23101: {
                                                                                    'port_c_scope_23102: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_23106: {
                                                                                                *Sc.offset((n * ian + m) as isize) = *(*(*(*OLP0
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_22965: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_22969: {
                                                                                    'port_c_scope_22970: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_22974: {
                                                                                                sumS = 0.0f64;
                                                                                                'port_c_scope_22976: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_23035: {
                                                                                                            sumS
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Sc.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumS;
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else if *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            < i
                                                            && *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                                < j
                                                        {
                                                            'port_c_scope_20515: {
                                                                if CGlobals::SO_switch
                                                                    == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Hub_U_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Constraint_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCS_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    && CGlobals::Zeeman_NCO_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_20811: {
                                                                        'port_c_scope_22008: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_22761: {
                                                                                    'port_c_scope_22762: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_22766: {
                                                                                                *Hc00r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01i.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_22009: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_22507: {
                                                                                    'port_c_scope_22508: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_22512: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_22517: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_22581: {
                                                                                                            sumH00r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00r.offset((n * ian + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11r.offset((n * ian + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01r.offset((n * ian + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01i.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *Hc00r_tmp.offset((m * jan + n) as isize) = sumH00r;
                                                                                                *Hc11r_tmp.offset((m * jan + n) as isize) = sumH11r;
                                                                                                *Hc01r_tmp.offset((m * jan + n) as isize) = sumH01r;
                                                                                                *Hc01i_tmp.offset((m * jan + n) as isize) = sumH01i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_22010: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_22014: {
                                                                                    'port_c_scope_22015: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_22019: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_22024: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_22327: {
                                                                                                            sumH00r
                                                                                                                += *Hc00r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *Hc11r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *Hc01r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *Hc01i_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    'port_c_scope_20812: {
                                                                        'port_c_scope_20813: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_21760: {
                                                                                    'port_c_scope_21761: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_21765: {
                                                                                                *Hc00r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc00i.offset((n * ian + m) as isize) = *(*(*(*(*ImNL
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc11i.offset((n * ian + m) as isize) = *(*(*(*(*ImNL
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01r.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                                *Hc01i.offset((n * ian + m) as isize) = *(*(*(*(*Hks
                                                                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize)
                                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mi as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_20814: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_21398: {
                                                                                    'port_c_scope_21399: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_21403: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH00i = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH11i = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_21410: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_21504: {
                                                                                                            sumH00r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00r.offset((n * ian + k) as isize);
                                                                                                            sumH00i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc00i.offset((n * ian + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11r.offset((n * ian + k) as isize);
                                                                                                            sumH11i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc11i.offset((n * ian + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01r.offset((n * ian + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Hc01i.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *Hc00r_tmp.offset((m * jan + n) as isize) = sumH00r;
                                                                                                *Hc00i_tmp.offset((m * jan + n) as isize) = sumH00i;
                                                                                                *Hc11r_tmp.offset((m * jan + n) as isize) = sumH11r;
                                                                                                *Hc11i_tmp.offset((m * jan + n) as isize) = sumH11i;
                                                                                                *Hc01r_tmp.offset((m * jan + n) as isize) = sumH01r;
                                                                                                *Hc01i_tmp.offset((m * jan + n) as isize) = sumH01i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_20815: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_20819: {
                                                                                    'port_c_scope_20820: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_20824: {
                                                                                                sumH00r = 0.0f64;
                                                                                                sumH00i = 0.0f64;
                                                                                                sumH11r = 0.0f64;
                                                                                                sumH11i = 0.0f64;
                                                                                                sumH01r = 0.0f64;
                                                                                                sumH01i = 0.0f64;
                                                                                                'port_c_scope_20831: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_21142: {
                                                                                                            sumH00r
                                                                                                                += *Hc00r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH00i
                                                                                                                += *Hc00i_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11r
                                                                                                                += *Hc11r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH11i
                                                                                                                += *Hc11i_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01r
                                                                                                                += *Hc01r_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                            sumH01i
                                                                                                                += *Hc01i_tmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH00r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH00i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH11r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH11i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumH01r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = sumH01i;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r;
                                                                                                (*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = -(*BLAS_H
                                                                                                    .offset(
                                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                if LNO_recalc_flag
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_20519: {
                                                                        'port_c_scope_20520: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_20753: {
                                                                                    'port_c_scope_20754: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_20758: {
                                                                                                *Sc.offset((n * ian + m) as isize) = *(*(*(*OLP0
                                                                                                    .offset(Mi as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_20521: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_20660: {
                                                                                    'port_c_scope_20661: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_20665: {
                                                                                                sumS = 0.0f64;
                                                                                                'port_c_scope_20667: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < ian {
                                                                                                        'port_c_scope_20686: {
                                                                                                            sumS
                                                                                                                += *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mi as isize))
                                                                                                                    .offset((m * ian + k) as isize)
                                                                                                                    * *Sc.offset((n * ian + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                *Stmp.offset((m * jan + n) as isize) = sumS;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_20522: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ino {
                                                                                'port_c_scope_20526: {
                                                                                    'port_c_scope_20527: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jno
                                                                                        {
                                                                                            'port_c_scope_20531: {
                                                                                                sumS = 0.0f64;
                                                                                                'port_c_scope_20533: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < jan {
                                                                                                        'port_c_scope_20593: {
                                                                                                            sumS
                                                                                                                += *Stmp.offset((m * jan + k) as isize)
                                                                                                                    * *(*(*CGlobals::LNO_coes.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(Mj as isize))
                                                                                                                        .offset((n * jan + k) as isize);
                                                                                                        }
                                                                                                        k += 1;
                                                                                                    }
                                                                                                }
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .r = sumS;
                                                                                                (*BLAS_OLP
                                                                                                    .offset(
                                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                                    ))
                                                                                                    .i = 0.0f64;
                                                                                            }
                                                                                            n += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_20018: {
                                                        if i <= *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            && j <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_20378: {
                                                                ni = ian;
                                                                nj = jan;
                                                            }
                                                        } else if i
                                                            <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                            && *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                                < j
                                                        {
                                                            'port_c_scope_20381: {
                                                                ni = ian;
                                                                nj = jno;
                                                            }
                                                        } else if *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            < i
                                                            && j <= *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_20384: {
                                                                ni = ino;
                                                                nj = jan;
                                                            }
                                                        } else if *CGlobals::FNAN_DCLNO
                                                            .offset(Gc_AN as isize)
                                                            < i
                                                            && *CGlobals::FNAN_DCLNO
                                                                .offset(Gc_AN as isize)
                                                                < j
                                                        {
                                                            'port_c_scope_20387: {
                                                                ni = ino;
                                                                nj = jno;
                                                            }
                                                        }
                                                        'port_c_scope_20020: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ni {
                                                                'port_c_scope_20115: {
                                                                    'port_c_scope_20116: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < nj {
                                                                            'port_c_scope_20120: {
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + n + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r = 0.0f64;
                                                                                (*BLAS_H
                                                                                    .offset(
                                                                                        ((Anum + m - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (Bnum + n + NUMH - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i = 0.0f64;
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        if LNO_recalc_flag
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_20023: {
                                                                'port_c_scope_20024: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ni {
                                                                        'port_c_scope_20028: {
                                                                            'port_c_scope_20029: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < nj {
                                                                                    'port_c_scope_20033: {
                                                                                        (*BLAS_OLP
                                                                                            .offset(
                                                                                                ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                    + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .r = 0.0f64;
                                                                                        (*BLAS_OLP
                                                                                            .offset(
                                                                                                ((Bnum + n - 1 as ::core::ffi::c_int) * NUMH
                                                                                                    + (Anum + m - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .i = 0.0f64;
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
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
                if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_19907: {
                        if CGlobals::myworld2_DCLNO == 0 as ::core::ffi::c_int {
                            'port_c_scope_19910: {
                                MPI_Bcast(
                                    BLAS_H.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex
                                        as *mut ::core::ffi::c_void,
                                    ((NUM * NUM) as usize).wrapping_mul(::core::mem::size_of::<
                                        dcomplex,
                                    >(
                                    )
                                        as usize)
                                        as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_byte as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    0 as ::core::ffi::c_int,
                                    *CGlobals::MPI_CommWD2_DCLNO
                                        .offset(CGlobals::myworld2_DCLNO as isize),
                                );
                                if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                                    'port_c_scope_19914: {
                                        MPI_Bcast(
                                            BLAS_OLP.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut dcomplex
                                                as *mut ::core::ffi::c_void,
                                            ((NUM * NUM) as usize).wrapping_mul(
                                                ::core::mem::size_of::<dcomplex>() as usize,
                                            )
                                                as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_byte
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            0 as ::core::ffi::c_int,
                                            *CGlobals::MPI_CommWD2_DCLNO
                                                .offset(CGlobals::myworld2_DCLNO as isize),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                if Gc_AN == 1 as ::core::ffi::c_int {
                    'port_c_scope_19886: {}
                }
                if LNO_recalc_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_19535: {
                        'port_c_scope_19536: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUMH {
                                'port_c_scope_19822: {
                                    'port_c_scope_19823: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= NUMH {
                                            'port_c_scope_19827: {
                                                *(*C.offset(i1 as isize)).offset(j1 as isize) =
                                                    *BLAS_OLP.offset(
                                                        ((j1 - 1 as ::core::ffi::c_int) * NUMH
                                                            + (i1 - 1 as ::core::ffi::c_int))
                                                            as isize,
                                                    );
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        bcast_flag = 1 as ::core::ffi::c_int;
                        Eigen_PHH(
                            *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                            C,
                            ko,
                            NUMH,
                            NUMH,
                            bcast_flag,
                        );
                        'port_c_scope_19539: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= NUMH {
                                *ko.offset(l as isize) =
                                    1.0f64 / sqrt(fabs(*ko.offset(l as isize)));
                                l += 1;
                            }
                        }
                        'port_c_scope_19540: {
                            i = 0 as ::core::ffi::c_int;
                            while i < NUM * NUM {
                                'port_c_scope_19735: {
                                    (*BLAS_OLP.offset(i as isize)).r = 0.0f64;
                                    (*BLAS_OLP.offset(i as isize)).i = 0.0f64;
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_19541: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUMH {
                                'port_c_scope_19545: {
                                    'port_c_scope_19546: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= NUMH {
                                            'port_c_scope_19550: {
                                                (*BLAS_OLP.offset(
                                                    ((j1 - 1 as ::core::ffi::c_int) * NUM
                                                        + (i1 - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .r = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *ko.offset(j1 as isize);
                                                (*BLAS_OLP.offset(
                                                    ((j1 - 1 as ::core::ffi::c_int) * NUM
                                                        + (i1 - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .i = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *ko.offset(j1 as isize);
                                                (*BLAS_OLP.offset(
                                                    ((j1 + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                        + (i1 + NUMH - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .r = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r * *ko.offset(j1 as isize);
                                                (*BLAS_OLP.offset(
                                                    ((j1 + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                        + (i1 + NUMH - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .i = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i * *ko.offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                if Gc_AN == 1 as ::core::ffi::c_int {
                    'port_c_scope_19514: {}
                }
                ns = *is1.offset(myid2 as isize);
                ne = *ie1.offset(myid2 as isize);
                BM = NUM;
                BN = ne - ns + 1 as ::core::ffi::c_int;
                BK = NUM;
                ctmp1.r = 1.0f64;
                ctmp1.i = 0.0f64;
                ctmp2.r = 0.0f64;
                ctmp2.i = 0.0f64;
                if (0 as ::core::ffi::c_int) < BN {
                    'port_c_scope_19398: {
                        zgemm_(
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut BM,
                            &raw mut BN,
                            &raw mut BK,
                            &raw mut ctmp1,
                            BLAS_H.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
                            &raw mut BM,
                            BLAS_OLP.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BK,
                            &raw mut ctmp2,
                            BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BM,
                        );
                    }
                }
                ns = *is1.offset(myid2 as isize);
                ne = *ie1.offset(myid2 as isize);
                BM = NUM;
                BN = ne - ns + 1 as ::core::ffi::c_int;
                BK = NUM;
                ctmp1.r = 1.0f64;
                ctmp1.i = 0.0f64;
                ctmp2.r = 0.0f64;
                ctmp2.i = 0.0f64;
                if (0 as ::core::ffi::c_int) < BN {
                    'port_c_scope_19289: {
                        zgemm_(
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut BM,
                            &raw mut BN,
                            &raw mut BK,
                            &raw mut ctmp1,
                            BLAS_OLP.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
                            &raw mut BM,
                            BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BK,
                            &raw mut ctmp2,
                            BLAS_H.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BM,
                        );
                    }
                }
                'port_c_scope_16125: {
                    j1 = ns;
                    while j1 <= ne {
                        'port_c_scope_19237: {
                            'port_c_scope_19238: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_19242: {
                                        *(*C.offset(j1 as isize)).offset(i1 as isize) = *BLAS_H
                                            .offset(
                                                ((j1 - 1 as ::core::ffi::c_int) * NUM + i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            );
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        j1 += 1;
                    }
                }
                if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_19202: {
                        BroadCast_ComplexMatrix(
                            *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                            C,
                            NUM,
                            is1,
                            ie1,
                            myid2,
                            numprocs2,
                            stat_send,
                            request_send,
                            request_recv,
                        );
                    }
                }
                if Gc_AN == 1 as ::core::ffi::c_int {
                    'port_c_scope_19197: {}
                }
                if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_19164: {
                        MPI_Bcast(
                            HO_TC.offset(Mc_AN as isize) as *mut ::core::ffi::c_int
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            0 as ::core::ffi::c_int,
                            *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                        );
                    }
                }
                if SCF_iter <= 2 as ::core::ffi::c_int {
                    'port_c_scope_19142: {
                        NUM2 = NUM;
                    }
                } else {
                    'port_c_scope_19143: {
                        NUM2 = *HO_TC.offset(Mc_AN as isize) + 100 as ::core::ffi::c_int;
                    }
                }
                if NUM < NUM2 {
                    NUM2 = NUM;
                }
                if numprocs2 <= NUM2 {
                    'port_c_scope_19004: {
                        'port_c_scope_19073: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs2 {
                                'port_c_scope_19077: {
                                    *is2.offset(ID as isize) =
                                        NUM2 * ID / numprocs2 + 1 as ::core::ffi::c_int;
                                    *ie2.offset(ID as isize) =
                                        NUM2 * (ID + 1 as ::core::ffi::c_int) / numprocs2;
                                }
                                ID += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_19005: {
                        'port_c_scope_19006: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < NUM2 {
                                'port_c_scope_19042: {
                                    *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                    *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                                }
                                ID += 1;
                            }
                        }
                        'port_c_scope_19007: {
                            ID = NUM2;
                            while ID < numprocs2 {
                                'port_c_scope_19011: {
                                    *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                                    *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                                }
                                ID += 1;
                            }
                        }
                    }
                }
                bcast_flag = 0 as ::core::ffi::c_int;
                Eigen_PHH(
                    *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                    C,
                    ko,
                    NUM,
                    NUM2,
                    bcast_flag,
                );
                'port_c_scope_16134: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= NUM {
                        'port_c_scope_18911: {
                            'port_c_scope_18912: {
                                j1 = *is2.offset(myid2 as isize);
                                while j1 <= *ie2.offset(myid2 as isize) {
                                    'port_c_scope_18916: {
                                        *BLAS_H.offset(
                                            ((j1 - 1 as ::core::ffi::c_int) * NUM + i1
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) = *(*C.offset(i1 as isize)).offset(j1 as isize);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                ns = *is2.offset(myid2 as isize);
                ne = *ie2.offset(myid2 as isize);
                BM = NUM;
                BN = ne - ns + 1 as ::core::ffi::c_int;
                BK = NUM;
                ctmp1.r = 1.0f64;
                ctmp1.i = 0.0f64;
                ctmp2.r = 0.0f64;
                ctmp2.i = 0.0f64;
                if (0 as ::core::ffi::c_int) < BN {
                    'port_c_scope_18777: {
                        zgemm_(
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut BM,
                            &raw mut BN,
                            &raw mut BK,
                            &raw mut ctmp1,
                            BLAS_OLP.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
                            &raw mut BM,
                            BLAS_H.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BK,
                            &raw mut ctmp2,
                            BLAS_C.offset(((ns - 1 as ::core::ffi::c_int) * NUM) as isize)
                                as *mut dcomplex,
                            &raw mut BM,
                        );
                    }
                }
                'port_c_scope_16145: {
                    j1 = ns;
                    while j1 <= ne {
                        'port_c_scope_18723: {
                            'port_c_scope_18724: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_18728: {
                                        *(*C.offset(j1 as isize)).offset(i1 as isize) = *BLAS_C
                                            .offset(
                                                ((j1 - 1 as ::core::ffi::c_int) * NUM + i1
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            );
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        j1 += 1;
                    }
                }
                if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
                    'port_c_scope_18671: {
                        BroadCast_ComplexMatrix(
                            *CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize),
                            C,
                            NUM,
                            is2,
                            ie2,
                            myid2,
                            numprocs2,
                            stat_send,
                            request_send,
                            request_recv,
                        );
                    }
                }
                'port_c_scope_16147: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= NUM2 {
                        'port_c_scope_18618: {
                            'port_c_scope_18619: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= NUM {
                                    'port_c_scope_18623: {
                                        *BLAS_H.offset(
                                            ((j1 - 1 as ::core::ffi::c_int) * NUM
                                                + (i1 - 1 as ::core::ffi::c_int))
                                                as isize,
                                        ) = *(*C.offset(i1 as isize)).offset(j1 as isize);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                    || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16204: {
                        'port_c_scope_16205: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUM2 {
                                'port_c_scope_18552: {
                                    *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize) =
                                        *ko.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        Erange = 10.0f64 / 27.2113845f64;
                        i = 1 as ::core::ffi::c_int;
                        ip = 1 as ::core::ffi::c_int;
                        po1 = 0 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_18493: {
                                if CGlobals::ChemP - Erange
                                    < *(*EVal.offset(Mc_AN as isize)).offset(i as isize)
                                {
                                    'port_c_scope_18509: {
                                        ip = i;
                                        po1 = 1 as ::core::ffi::c_int;
                                    }
                                }
                                i += 1;
                            }
                            if !(po1 == 0 as ::core::ffi::c_int && i <= NUM2) {
                                break;
                            }
                        }
                        *LO_TC.offset(Mc_AN as isize) = ip;
                        i = 1 as ::core::ffi::c_int;
                        ip = NUM2;
                        po1 = 0 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_18430: {
                                if CGlobals::ChemP + Erange
                                    < *(*EVal.offset(Mc_AN as isize)).offset(i as isize)
                                {
                                    'port_c_scope_18448: {
                                        ip = i;
                                        po1 = 1 as ::core::ffi::c_int;
                                    }
                                }
                                i += 1;
                            }
                            if !(po1 == 0 as ::core::ffi::c_int && i <= NUM2) {
                                break;
                            }
                        }
                        *HO_TC.offset(Mc_AN as isize) = ip;
                        n2 = *HO_TC.offset(Mc_AN as isize) - *LO_TC.offset(Mc_AN as isize)
                            + 3 as ::core::ffi::c_int;
                        if n2 < 1 as ::core::ffi::c_int {
                            n2 = 1 as ::core::ffi::c_int;
                        }
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_16221: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_16225: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    Bnum = *MP.offset(h_AN as isize);
                                    'port_c_scope_16230: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_16234: {
                                                'port_c_scope_16235: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno2 {
                                                        'port_c_scope_16239: {
                                                            size_Residues +=
                                                                n2 * 3 as ::core::ffi::c_int;
                                                            'port_c_scope_16241: {
                                                                spin = 0 as ::core::ffi::c_int;
                                                                while spin
                                                                    <= 2 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_18266: {
                                                                        let fresh7 = &raw mut *(*(*(*(*Residues
                                                                            .offset(spin as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize);
                                                                        *fresh7 = malloc(
                                                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                                                .wrapping_mul(n2 as size_t),
                                                                        ) as *mut dcomplex;
                                                                    }
                                                                    spin += 1;
                                                                }
                                                            }
                                                            'port_c_scope_16242: {
                                                                spin = 0 as ::core::ffi::c_int;
                                                                while spin
                                                                    <= 2 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_18135: {
                                                                        (*(*(*(*(*(*Residues.offset(spin as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .r = 0.0f64;
                                                                        (*(*(*(*(*(*Residues.offset(spin as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .r = 0.0f64;
                                                                        (*(*(*(*(*(*Residues.offset(spin as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .i = 0.0f64;
                                                                        (*(*(*(*(*(*Residues.offset(spin as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .i = 0.0f64;
                                                                    }
                                                                    spin += 1;
                                                                }
                                                            }
                                                            'port_c_scope_16243: {
                                                                i1 = 1 as ::core::ffi::c_int;
                                                                while i1
                                                                    < *LO_TC.offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_17442: {
                                                                        tmp1 = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .r += tmp1;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .r
                                                                            += tmp1
                                                                                * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                        tmp1 = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i + NUMH
                                                                                    - 1 as ::core::ffi::c_int) * NUM
                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i + NUMH
                                                                                        - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .r += tmp1;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .r
                                                                            += tmp1
                                                                                * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                        tmp1 = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .r += tmp1;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .r
                                                                            += tmp1
                                                                                * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                        tmp1 = -(*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .i += tmp1;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .i
                                                                            += tmp1
                                                                                * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                    }
                                                                    i1 += 1;
                                                                }
                                                            }
                                                            if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                || CGlobals::Hub_U_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                || 1 as ::core::ffi::c_int
                                                                    <= CGlobals::Constraint_NCS_switch
                                                                || CGlobals::Zeeman_NCS_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                || CGlobals::Zeeman_NCO_switch
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_17058: {
                                                                    'port_c_scope_17059: {
                                                                        i1 =
                                                                            1 as ::core::ffi::c_int;
                                                                        while i1
                                                                            < *LO_TC.offset(
                                                                                Mc_AN as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_17063: {
                                                                                tmp1 = -(*BLAS_H
                                                                                    .offset(
                                                                                        ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                            * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    * (*BLAS_H
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                    + (*BLAS_H
                                                                                        .offset(
                                                                                            ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                                * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        * (*BLAS_H
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .r;
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .i += tmp1;
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .i
                                                                                    += tmp1
                                                                                        * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                                tmp1 = -(*BLAS_H
                                                                                    .offset(
                                                                                        ((1 as ::core::ffi::c_int + i + NUMH
                                                                                            - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    * (*BLAS_H
                                                                                        .offset(
                                                                                            ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                    + (*BLAS_H
                                                                                        .offset(
                                                                                            ((1 as ::core::ffi::c_int + i + NUMH
                                                                                                - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        * (*BLAS_H
                                                                                            .offset(
                                                                                                ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .r;
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .i += tmp1;
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .i
                                                                                    += tmp1
                                                                                        * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            'port_c_scope_16245: {
                                                                i1 = *LO_TC.offset(Mc_AN as isize);
                                                                while i1
                                                                    <= *HO_TC.offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_16249: {
                                                                        i2 = i1 - *LO_TC.offset(Mc_AN as isize)
                                                                            + 2 as ::core::ffi::c_int;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i2 as isize))
                                                                            .r = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i2 as isize))
                                                                            .r = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i + NUMH
                                                                                    - 1 as ::core::ffi::c_int) * NUM
                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i + NUMH
                                                                                        - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i2 as isize))
                                                                            .r = (*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .r
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i2 as isize))
                                                                            .i = -(*BLAS_H
                                                                            .offset(
                                                                                ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                    * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                            ))
                                                                            .r
                                                                            * (*BLAS_H
                                                                                .offset(
                                                                                    ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                        + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                            + (*BLAS_H
                                                                                .offset(
                                                                                    ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                        * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                ))
                                                                                .i
                                                                                * (*BLAS_H
                                                                                    .offset(
                                                                                        ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r;
                                                                        if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                            || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                                                                            || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                                                                            || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                                                                            || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_16257: {
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i2 as isize))
                                                                                    .i = -(*BLAS_H
                                                                                    .offset(
                                                                                        ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                            * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    * (*BLAS_H
                                                                                        .offset(
                                                                                            ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                    + (*BLAS_H
                                                                                        .offset(
                                                                                            ((1 as ::core::ffi::c_int + i - 1 as ::core::ffi::c_int)
                                                                                                * NUM + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        * (*BLAS_H
                                                                                            .offset(
                                                                                                ((Bnum + j - 1 as ::core::ffi::c_int) * NUM
                                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .r;
                                                                                (*(*(*(*(*(*Residues
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i2 as isize))
                                                                                    .i = -(*BLAS_H
                                                                                    .offset(
                                                                                        ((1 as ::core::ffi::c_int + i + NUMH
                                                                                            - 1 as ::core::ffi::c_int) * NUM
                                                                                            + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                    ))
                                                                                    .r
                                                                                    * (*BLAS_H
                                                                                        .offset(
                                                                                            ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                    + (*BLAS_H
                                                                                        .offset(
                                                                                            ((1 as ::core::ffi::c_int + i + NUMH
                                                                                                - 1 as ::core::ffi::c_int) * NUM
                                                                                                + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                        ))
                                                                                        .i
                                                                                        * (*BLAS_H
                                                                                            .offset(
                                                                                                ((Bnum + j + NUMH - 1 as ::core::ffi::c_int) * NUM
                                                                                                    + (i1 - 1 as ::core::ffi::c_int)) as isize,
                                                                                            ))
                                                                                            .r;
                                                                            }
                                                                        }
                                                                    }
                                                                    i1 += 1;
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
                                h_AN += 1;
                            }
                        }
                    }
                }
                if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                    || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16154: {
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 0 as ::core::ffi::c_int;
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 1 as ::core::ffi::c_int;
    }
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(mode, b"full\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11307: {
            'port_c_scope_12475: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_15586: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_15591: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < *Msize.offset(Mc_AN as isize) + 3 as ::core::ffi::c_int {
                                'port_c_scope_15960: {
                                    *(*PDOS_DC
                                        .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                    .offset(i1 as isize) = 0.0f64;
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_15592: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_15614: {
                                    'port_c_scope_15615: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_15619: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_15623: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno2 {
                                                        'port_c_scope_15627: {
                                                            tmp1 = *(*(*(*OLP0
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *(*PDOS_DC.offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ) += ((*(*(*(*(*(*Residues
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r + (*(*(*(*(*(*Residues
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r) * tmp1;
                                                            *(*PDOS_DC.offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) += ((*(*(*(*(*(*Residues
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r + (*(*(*(*(*(*Residues
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                (Mc_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .r) * tmp1;
                                                            'port_c_scope_15631: {
                                                                i1 = *LO_TC.offset(Mc_AN as isize);
                                                                while i1
                                                                    <= *HO_TC.offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_15635: {
                                                                        i2 = i1 - *LO_TC.offset(Mc_AN as isize)
                                                                            + 2 as ::core::ffi::c_int;
                                                                        *(*PDOS_DC
                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i2 as isize)
                                                                            += ((*(*(*(*(*(*Residues
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize))
                                                                                .r
                                                                                + (*(*(*(*(*(*Residues
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i2 as isize))
                                                                                    .r) * tmp1;
                                                                    }
                                                                    i1 += 1;
                                                                }
                                                            }
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            Dnum = 100.0f64;
            if SCF_iter <= 2 as ::core::ffi::c_int {
                'port_c_scope_15518: {
                    ChemP_MIN = -10.0f64;
                    ChemP_MAX = 10.0f64;
                }
            } else {
                'port_c_scope_15519: {
                    ChemP_MIN = CGlobals::ChemP - 5.0f64;
                    ChemP_MAX = CGlobals::ChemP + 5.0f64;
                }
            }
            loop {
                'port_c_scope_15208: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    My_Num_State = 0.0f64;
                    'port_c_scope_15222: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_15327: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                My_Num_State += *(*PDOS_DC
                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                                'port_c_scope_15331: {
                                    i = *LO_TC.offset(Mc_AN as isize);
                                    while i <= *HO_TC.offset(Mc_AN as isize) {
                                        'port_c_scope_15353: {
                                            i1 = i - *LO_TC.offset(Mc_AN as isize)
                                                + 2 as ::core::ffi::c_int;
                                            x = (*(*EVal.offset(Mc_AN as isize))
                                                .offset(i as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            ex = exp(x);
                                            ex1 = 1.0f64 + ex;
                                            coe = *(*PDOS_DC.offset(
                                                (Mc_AN - 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(i1 as isize);
                                            My_Num_State += coe / ex1;
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += 1;
                        }
                    }
                    MPI_Allreduce(
                        &raw mut My_Num_State as *const ::core::ffi::c_void,
                        &raw mut Num_State as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                        CGlobals::mpi_comm_level1,
                    );
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-12f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    if myid0 == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_15232: {
                            printf(
                                b"loopN=%2d ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                loopN,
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
            My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_12488: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_14988: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        My_Eele0[0 as ::core::ffi::c_int as usize] += *(*PDOS_DC
                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                        .offset(1 as ::core::ffi::c_int as isize);
                        'port_c_scope_14992: {
                            i = *LO_TC.offset(Mc_AN as isize);
                            while i <= *HO_TC.offset(Mc_AN as isize) {
                                'port_c_scope_15014: {
                                    i1 =
                                        i - *LO_TC.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                                    x = (*(*EVal.offset(Mc_AN as isize)).offset(i as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                    My_Eele0[0 as ::core::ffi::c_int as usize] += FermiF
                                        * *(*EVal.offset(Mc_AN as isize)).offset(i as isize)
                                        * *(*PDOS_DC
                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                        .offset(i1 as isize);
                                }
                                i += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                (&raw mut My_Eele0 as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_12493: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_14643: {
                        'port_c_scope_14644: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_14648: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_14652: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_14656: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_14660: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_14774: {
                                                            'port_c_scope_14775: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_14779: {
                                                                        *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = 0.0f64;
                                                                        *(*(*(*(*EDM.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = 0.0f64;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                if (CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                    || CGlobals::Hub_U_switch
                                                        == 1 as ::core::ffi::c_int
                                                    || 1 as ::core::ffi::c_int
                                                        <= CGlobals::Constraint_NCS_switch
                                                    || CGlobals::Zeeman_NCS_switch
                                                        == 1 as ::core::ffi::c_int
                                                    || CGlobals::Zeeman_NCO_switch
                                                        == 1 as ::core::ffi::c_int)
                                                    && spin == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14663: {
                                                        'port_c_scope_14664: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_14668: {
                                                                    'port_c_scope_14669: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_14673: {
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = 0.0f64;
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = 0.0f64;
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
                                            h_AN += 1;
                                        }
                                    }
                                }
                                Mc_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            'port_c_scope_12494: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_13281: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_13286: {
                            i1 = *LO_TC.offset(Mc_AN as isize);
                            while i1 <= *HO_TC.offset(Mc_AN as isize) {
                                'port_c_scope_14521: {
                                    x = (*(*EVal.offset(Mc_AN as isize)).offset(i1 as isize)
                                        - CGlobals::ChemP)
                                        * CGlobals::Beta;
                                    if x <= -max_x {
                                        x = -max_x;
                                    }
                                    if max_x <= x {
                                        x = max_x;
                                    }
                                    *ko.offset(i1 as isize) = 1.0f64 / (1.0f64 + exp(x));
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_13287: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_13311: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_13315: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_13319: {
                                                'port_c_scope_13320: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno2 {
                                                        'port_c_scope_13324: {
                                                            *(*(*(*(*CDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*EDM.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*CDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*EDM.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*CDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*EDM.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            *(*(*(*(*CDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .i;
                                                            *(*(*(*(*EDM.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                (*(*(*(*(*(*Residues.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .i;
                                                            if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                || CGlobals::Hub_U_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                || 1 as ::core::ffi::c_int
                                                                    <= CGlobals::Constraint_NCS_switch
                                                                || CGlobals::Zeeman_NCS_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                || CGlobals::Zeeman_NCO_switch
                                                                    == 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_13950: {
                                                                    *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = (*(*(*(*(*(*Residues
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .i;
                                                                    *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = (*(*(*(*(*(*Residues
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .i;
                                                                }
                                                            }
                                                            'port_c_scope_13334: {
                                                                i1 = *LO_TC.offset(Mc_AN as isize);
                                                                while i1
                                                                    <= *HO_TC.offset(Mc_AN as isize)
                                                                {
                                                                    'port_c_scope_13338: {
                                                                        i2 = i1 - *LO_TC.offset(Mc_AN as isize)
                                                                            + 2 as ::core::ffi::c_int;
                                                                        tmp1 = *ko.offset(i1 as isize)
                                                                            * (*(*(*(*(*(*Residues
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize))
                                                                                .r;
                                                                        sum1 = tmp1;
                                                                        sum2 = tmp1
                                                                            * *(*EVal.offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                            .offset(i1 as isize);
                                                                        *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum1;
                                                                        *(*(*(*(*EDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum2;
                                                                        tmp1 = *ko.offset(i1 as isize)
                                                                            * (*(*(*(*(*(*Residues
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize))
                                                                                .r;
                                                                        sum1 = tmp1;
                                                                        sum2 = tmp1
                                                                            * *(*EVal.offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                            .offset(i1 as isize);
                                                                        *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum1;
                                                                        *(*(*(*(*EDM.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum2;
                                                                        tmp1 = *ko.offset(i1 as isize)
                                                                            * (*(*(*(*(*(*Residues
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize))
                                                                                .r;
                                                                        sum1 = tmp1;
                                                                        sum2 = tmp1
                                                                            * *(*EVal.offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                            .offset(i1 as isize);
                                                                        *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum1;
                                                                        *(*(*(*(*EDM.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum2;
                                                                        tmp1 = *ko.offset(i1 as isize)
                                                                            * (*(*(*(*(*(*Residues
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(i2 as isize))
                                                                                .i;
                                                                        sum1 = tmp1;
                                                                        sum2 = tmp1
                                                                            * *(*EVal.offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                            .offset(i1 as isize);
                                                                        *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum1;
                                                                        *(*(*(*(*EDM.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) += sum2;
                                                                        if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                            || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                                                                            || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                                                                            || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                                                                            || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13362: {
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += *ko.offset(i1 as isize)
                                                                                        * (*(*(*(*(*(*Residues
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize))
                                                                                            .offset(i2 as isize))
                                                                                            .i;
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize)
                                                                                    += *ko.offset(i1 as isize)
                                                                                        * (*(*(*(*(*(*Residues
                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize))
                                                                                            .offset(i2 as isize))
                                                                                            .i;
                                                                            }
                                                                        }
                                                                    }
                                                                    i1 += 1;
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
                                h_AN += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
            if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
                CGlobals::Matomnum = 0 as ::core::ffi::c_int;
            }
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_12497: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_12600: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_12604: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_12608: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(j as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Constraint_NCS_switch
                                            == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12614: {
                                            'port_c_scope_12950: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12954: {
                                                        'port_c_scope_12955: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12959: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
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
                                    } else {
                                        'port_c_scope_12615: {
                                            'port_c_scope_12616: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12620: {
                                                        'port_c_scope_12621: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12625: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * (*(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(l as isize));
                                                                }
                                                                l += 1;
                                                            }
                                                        }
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
                    MA_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                (&raw mut My_Eele1 as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid0 == Host_ID {
                'port_c_scope_12521: {
                    printf(
                        b"Eele0=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11310: {
            if Eigen_MPI_flag == 0 as ::core::ffi::c_int
                || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
            {
                'port_c_scope_11313: {
                    Save_DOS_NonCol(Residues, OLP0, EVal, LO_TC, HO_TC);
                }
            }
        }
    }
    if firsttime != 0 {
        'port_c_scope_11225: {
            PrintMemory(
                b"Divide_Conquer_LNO: Residues\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(size_Residues as usize) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
        }
    }
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int {
        CGlobals::Matomnum = 1 as ::core::ffi::c_int;
    }
    free(MP as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(Sc as *mut ::core::ffi::c_void);
    free(Stmp as *mut ::core::ffi::c_void);
    free(Hc00r as *mut ::core::ffi::c_void);
    free(Hc11r as *mut ::core::ffi::c_void);
    free(Hc01r as *mut ::core::ffi::c_void);
    free(Hc00i as *mut ::core::ffi::c_void);
    free(Hc11i as *mut ::core::ffi::c_void);
    free(Hc01i as *mut ::core::ffi::c_void);
    free(Hc00r_tmp as *mut ::core::ffi::c_void);
    free(Hc11r_tmp as *mut ::core::ffi::c_void);
    free(Hc01r_tmp as *mut ::core::ffi::c_void);
    free(Hc00i_tmp as *mut ::core::ffi::c_void);
    free(Hc11i_tmp as *mut ::core::ffi::c_void);
    free(Hc01i_tmp as *mut ::core::ffi::c_void);
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_iHNL_Size as *mut ::core::ffi::c_void);
    free(Rcv_iHNL_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
    free(Msize as *mut ::core::ffi::c_void);
    free(BLAS_H as *mut ::core::ffi::c_void);
    free(BLAS_C as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_10583: {
        i = 0 as ::core::ffi::c_int;
        while i < Max_Msize + 2 as ::core::ffi::c_int {
            'port_c_scope_10968: {
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_10585: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_10938: {
                free(*EVal.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    if Eigen_MPI_flag == 0 as ::core::ffi::c_int
        || Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid2 == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10671: {
            'port_c_scope_10672: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 3 as ::core::ffi::c_int {
                    'port_c_scope_10684: {
                        'port_c_scope_10685: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum {
                                'port_c_scope_10701: {
                                    Gc_AN = *CGlobals::M2G
                                        .offset((Mc_AN + 1 as ::core::ffi::c_int) as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_10705: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_10724: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_10728: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_10752: {
                                                            'port_c_scope_10753: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_10781: {
                                                                        free(
                                                                            *(*(*(*(*Residues.offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*Residues
                                                                    .offset(spin as isize))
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
                                                    *(*(*Residues.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(Residues as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_10588: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum {
            'port_c_scope_10649: {
                free(*PDOS_DC.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    if Eigen_MPI_flag == 1 as ::core::ffi::c_int && myid1 != 0 as ::core::ffi::c_int {
        CGlobals::Matomnum = 0 as ::core::ffi::c_int;
    }
    if SCF_iter == 2 as ::core::ffi::c_int {
        firsttime = 0 as ::core::ffi::c_int;
    }
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn Save_DOS_Col(
    mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVal: *mut *mut *mut ::core::ffi::c_double,
    mut LO_TC: *mut *mut ::core::ffi::c_int,
    mut HO_TC: *mut *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_34238: {
            printf(
                b"The DOS is supported for a range from -8 to 8 eV for the O(N) DC-LNO method.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_34195: {
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_34199: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    sprintf(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp_ev = fopen(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_ev.is_null() {
        'port_c_scope_34156: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_33492: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33792: {
                'port_c_scope_33793: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_33797: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            fprintf(
                                fp_ev,
                                b"<AN%dAN%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            fprintf(
                                fp_ev,
                                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                    + 1 as ::core::ffi::c_int,
                            );
                            'port_c_scope_33804: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1
                                    < *(*HO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                        - *(*LO_TC.offset(spin as isize)).offset(Mc_AN as isize)
                                        + 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_33843: {
                                        fprintf(
                                            fp_ev,
                                            b"%4d  %10.6f  \0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i1,
                                            *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(
                                                (i1 + *(*LO_TC.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    as isize,
                                            ),
                                        );
                                        'port_c_scope_33845: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_33857: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_33859: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_33875: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize);
                                                                'port_c_scope_33879: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        'port_c_scope_33883: {
                                                                            sum
                                                                                += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset((Mc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset((i1 + 2 as ::core::ffi::c_int) as isize)
                                                                                    * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp_ev,
                                                        b"%8.5f\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        sum,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_ev,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                    i1 += 1;
                                }
                            }
                            fprintf(
                                fp_ev,
                                b"AN%dAN%d>\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    fp_eig = fopen(
        &raw mut file_eig as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp_eig.is_null() && myid == Host_ID {
        'port_c_scope_33522: {
            fprintf(
                fp_eig,
                b"mode        5\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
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
                b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            fprintf(
                fp_eig,
                b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_33529: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_33688: {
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
            'port_c_scope_33533: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_33639: {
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
            'port_c_scope_33538: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_33560: {
                        'port_c_scope_33561: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_33573: {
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
        }
    }
    if myid == Host_ID {
        'port_c_scope_33506: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
        }
    }
    if !fp_ev.is_null() {
        fclose(fp_ev);
    }
}
unsafe extern "C" fn Save_DOS_NonCol(
    mut Residues: *mut *mut *mut *mut *mut *mut dcomplex,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVal: *mut *mut ::core::ffi::c_double,
    mut LO_TC: *mut ::core::ffi::c_int,
    mut HO_TC: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut SDup: ::core::ffi::c_double = 0.;
    let mut SDdn: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_12383: {
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_12387: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    sprintf(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp_ev = fopen(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_ev.is_null() {
        'port_c_scope_12341: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_11356: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11698: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                theta = *CGlobals::Angle0_Spin.offset(Gc_AN as isize);
                phi = *CGlobals::Angle1_Spin.offset(Gc_AN as isize);
                sit = sin(theta);
                cot = cos(theta);
                sip = sin(phi);
                cop = cos(phi);
                fprintf(
                    fp_ev,
                    b"<AN%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Gc_AN,
                );
                fprintf(
                    fp_ev,
                    b"%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *HO_TC.offset(Mc_AN as isize) - *LO_TC.offset(Mc_AN as isize)
                        + 1 as ::core::ffi::c_int,
                    *HO_TC.offset(Mc_AN as isize) - *LO_TC.offset(Mc_AN as isize)
                        + 1 as ::core::ffi::c_int,
                );
                'port_c_scope_11711: {
                    i1 = *LO_TC.offset(Mc_AN as isize);
                    while i1 <= *HO_TC.offset(Mc_AN as isize) {
                        'port_c_scope_11748: {
                            i2 = i1 - *LO_TC.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                            fprintf(
                                fp_ev,
                                b"%4d  %10.6f %10.6f \0" as *const u8 as *const ::core::ffi::c_char,
                                i1,
                                *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize),
                                *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize),
                            );
                            'port_c_scope_11751: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_11763: {
                                        Re11 = 0.0f64;
                                        Re22 = 0.0f64;
                                        Re12 = 0.0f64;
                                        Im12 = 0.0f64;
                                        'port_c_scope_11768: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_11863: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_11867: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_11871: {
                                                                Re11 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i2 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Re22 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i2 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Re12 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i2 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Im12 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    (Mc_AN
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i2 as isize))
                                                                .i * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        tmp1 = 0.5f64 * (Re11 + Re22);
                                        tmp2 = 0.5f64 * cot * (Re11 - Re22);
                                        tmp3 = (Re12 * cop - Im12 * sip) * sit;
                                        SDup = tmp1 + tmp2 + tmp3;
                                        SDdn = tmp1 - tmp2 - tmp3;
                                        fprintf(
                                            fp_ev,
                                            b"%8.5f %8.5f \0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            SDup,
                                            SDdn,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            fprintf(fp_ev, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        i1 += 1;
                    }
                }
                fprintf(
                    fp_ev,
                    b"AN%d>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Gc_AN,
                );
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_11387: {
            fprintf(
                fp_eig,
                b"mode        5\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      1\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                1 as ::core::ffi::c_int,
            );
            fprintf(
                fp_eig,
                b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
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
            'port_c_scope_11394: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11612: {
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
            'port_c_scope_11398: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11561: {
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
            'port_c_scope_11403: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11479: {
                        'port_c_scope_11480: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_11493: {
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
                b"<SpinAngle\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_11407: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11421: {
                        fprintf(
                            fp_eig,
                            b"%lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::Angle0_Spin.offset(i as isize),
                            *CGlobals::Angle1_Spin.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fprintf(
                fp_eig,
                b"SpinAngle>\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_11370: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
        }
    }
    if !fp_ev.is_null() {
        fclose(fp_ev);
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
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_byte: ompi_predefined_datatype_t;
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
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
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
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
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
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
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
        pub(super) static mut q2_GB: ::core::ffi::c_double;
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
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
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
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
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
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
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
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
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
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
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
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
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
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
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
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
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
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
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
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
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
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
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
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
