// Original source: source/Z2FH.c.
// /**********************************************************************
//   Z2FH.c
//   Code for calculating Z2 invariant by Fukui-Hatsugai Method
//   17/Nov/2015   Rename calB.c -> Z2FH.c by Hikaru Sawahata
//   24/Dec/2015   Modified for MPI        by Hikaru Sawahata
//
//   28/Feb/2017   Revision for arbitrary MPI process number by H.S.
//                 Not output Figure
//   04/Sep/2019   Improved routines to calculate overlap matrices
//                 for Berry phases in terms of efficiency and stability
// 		by Naoya Yamaguchi
//   16/Oct/2019   Introduced the improved routines to calculate
//                 overlap matrices for Berry phases for Berry curvatures
// 		by Hikaru Sawahata
//   12/Nov/2019   Modified indications of Z2 invariants by Naoya Yamaguchi
//   15/Nov/2019   Modified by Naoya Yamaguchi
//   19/Apr/2026   `Overlap_k1k2` inproved by Naoya Yamaguchi
//                 for efficiency and stability
//
//   Input FILE
//   Mesh Number   (Quarter BZ's mesh,This is not needed large)
//   Directionflag (only 4 plane:0, all plane:1)
//   Restartflag   (Restart number)
//
//   calB.c
//
//   Code for calculating Berry Curvature and Chern Number.
//   11/Sep/2015    Rename polB.c -> calB.c by Hikaru Sawahata
//   20/Oct/2015    Modified for MPI        by Hikaru Sawahata
//
//   polB.c:
//
//   code for calculating the electric polarization of bulk system using
//   Berry's phase.
//
//   Log of polB.c:
//
//      30/Nov/2005   Released by Taisuke Ozaki
//      27/Feb/2006   Modified by Fumiyuki Ishii
//      28/July/2006  Modified for MPI by Fumiyuki Ishii
//      19/Jan/2007   Modified by Taisuke Ozaki
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn atan2(__y: ::core::ffi::c_double, __x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fmod(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn round(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;

    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Gather(
        sendbuf: *const ::core::ffi::c_void,
        sendcount: ::core::ffi::c_int,
        sendtype: MPI_Datatype,
        recvbuf: *mut ::core::ffi::c_void,
        recvcount: ::core::ffi::c_int,
        recvtype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Gatherv(
        sendbuf: *const ::core::ffi::c_void,
        sendcount: ::core::ffi::c_int,
        sendtype: MPI_Datatype,
        recvbuf: *mut ::core::ffi::c_void,
        recvcounts: *const ::core::ffi::c_int,
        displs: *const ::core::ffi::c_int,
        recvtype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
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
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
    fn zhegv_(
        itype: *mut INTEGER,
        jobz: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut dcomplex,
        lda: *mut INTEGER,
        b: *mut dcomplex,
        ldb: *mut INTEGER,
        w: *mut ::core::ffi::c_double,
        work: *mut dcomplex,
        lwork: *mut INTEGER,
        rwork: *mut ::core::ffi::c_double,
        info: *mut INTEGER,
    );
    fn dstevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        D: *mut ::core::ffi::c_double,
        E: *mut ::core::ffi::c_double,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut INTEGER,
        IU: *mut INTEGER,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        Z: *mut ::core::ffi::c_double,
        LDZ: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        IWORK: *mut INTEGER,
        IFAIL: *mut INTEGER,
        INFO: *mut INTEGER,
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
    fn zgetrf_(
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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

macro_rules! ALLOCATE {
    ($TYPE:ty, $NAME:ident, $SIZE:expr) => {
        let mut $NAME: *mut $TYPE =
            malloc((::core::mem::size_of::<$TYPE>() as size_t).wrapping_mul($SIZE as size_t))
                as *mut $TYPE;
    };
}
macro_rules! DEALLOCATE {
    ($NAME:ident) => {
        free($NAME as *mut ::core::ffi::c_void);
        $NAME = NULL.cast();
    };
}
macro_rules! PRINTFF {
    ($($__VA_ARGS__:expr),+ $(,)?) => {{
        printf($($__VA_ARGS__),+);
        fflush(CGlobals::stdout);
    }};
}
macro_rules! MOD2 {
    ($VALUE:expr) => {
        if fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double) > 1.5f64 {
            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)
                - 2 as ::core::ffi::c_int as ::core::ffi::c_double
        } else if fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double) < -0.5f64 {
            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)
                + 2 as ::core::ffi::c_int as ::core::ffi::c_double
        } else {
            fmod($VALUE, 2 as ::core::ffi::c_int as ::core::ffi::c_double)
        }
    };
}
pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
pub const printout: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const dste_flag: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const AU2Mucm: ::core::ffi::c_double = 5721.52891433f64;
pub const Bohr: ::core::ffi::c_double = 0.529177f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fsize: ::core::ffi::c_int = 0;
    let mut fsize2: ::core::ffi::c_int = 0;
    let mut fsize3: ::core::ffi::c_int = 0;
    let mut fsize4: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinsize: ::core::ffi::c_int = 0;
    let mut diag_flag: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut hos: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut hog2: ::core::ffi::c_int = 0;
    let mut valnonmag: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut Nk: [::core::ffi::c_int; 4] = [0; 4];
    let mut kloop: [[::core::ffi::c_int; 4]; 4] = [[0; 4]; 4];
    let mut pflag: [::core::ffi::c_int; 4] = [0; 4];
    let mut hog: [::core::ffi::c_int; 1] = [0; 1];
    let mut metal: ::core::ffi::c_int = 0;
    let mut k1: [::core::ffi::c_double; 4] = [0.; 4];
    let mut k2: [::core::ffi::c_double; 4] = [0.; 4];
    let mut k3: [::core::ffi::c_double; 4] = [0.; 4];
    let mut k4: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Gabs: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Parb: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Phidden: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Phidden0: ::core::ffi::c_double = 0.;
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    let mut mulr: [::core::ffi::c_double; 2] = [0.; 2];
    let mut muli: [::core::ffi::c_double; 2] = [0.; 2];
    let mut kg: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut d: [::core::ffi::c_double; 4] = [0.; 4];
    let mut norm: ::core::ffi::c_double = 0.;
    let mut pele: ::core::ffi::c_double = 0.;
    let mut piony: ::core::ffi::c_double = 0.;
    let mut pall: ::core::ffi::c_double = 0.;
    let mut gdd: ::core::ffi::c_double = 0.;
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut psi: ::core::ffi::c_double = 0.;
    let mut sumpsi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut detr: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut EigenVal1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenVal2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenVal3: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenVal4: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenValR1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenValR2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenValR3: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EigenValR4: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Sop: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk1: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk2: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk3: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk4: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut WkR1: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut WkR2: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut WkR3: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut WkR4: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut comm1: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut numprocs2: ::core::ffi::c_int = 0;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut work1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut work2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Cdet: [dcomplex; 2] = [dcomplex { r: 0., i: 0. }; 2];
    let mut ipiv: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut arpo: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut AB_knum: ::core::ffi::c_int = 0;
    let mut S_knum: ::core::ffi::c_int = 0;
    let mut E_knum: ::core::ffi::c_int = 0;
    let mut num_ABloop0: ::core::ffi::c_int = 0;
    let mut AB_knum0: ::core::ffi::c_int = 0;
    let mut ik1: ::core::ffi::c_int = 0;
    let mut ik2: ::core::ffi::c_int = 0;
    let mut ik3: ::core::ffi::c_int = 0;
    let mut ABloop: ::core::ffi::c_int = 0;
    let mut ABloop0: ::core::ffi::c_int = 0;
    let mut abcount: ::core::ffi::c_int = 0;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut AB_Nk2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut AB_Nk3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ABmesh2ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut latticeLeft: ::core::ffi::c_double = 0.;
    let mut latticeRight: ::core::ffi::c_double = 0.;
    let mut latticeprocLeft: ::core::ffi::c_double = 0.;
    let mut latticeprocRight: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Init(&raw mut argc, &raw mut argv);
    comm1 = MPI_COMM_WORLD;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    dtime(&raw mut TStime);
    if myid == Host_ID {
        'port_c_scope_29950: {
            printf(
                b"\n******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" Z2FH:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" code for calculating the Z2 invariant of bulk systems\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" by Fukui-Hatsugai method.\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Copyright (C), 2019-2026, Hikaru Sawahata, Naoya Yamaguchi,\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Fumiyuki Ishii and Taisuke Ozaki \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to         \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" \n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Please cite the following article:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" H. Sawahata, N. Yamaguchi, H. Kotaka and F. Ishii,\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Jpn. J. Appl. Phys. 57, 030309 (2018).\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    let mut FileFlag: ::core::ffi::c_int = 0;
    let mut DirectionFlag: ::core::ffi::c_int = 0;
    let mut mesh1: ::core::ffi::c_int = 0;
    let mut DirectionRestart: ::core::ffi::c_int = 0;
    if myid == Host_ID {
        'port_c_scope_29901: {
            printf(b"Mesh1 Number(Half Direction):\0" as *const u8 as *const ::core::ffi::c_char);
            scanf(
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut mesh1,
            );
            printf(
                b"Calculate All plane?(0:No,1:Yes)\0" as *const u8 as *const ::core::ffi::c_char,
            );
            scanf(
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut DirectionFlag,
            );
            printf(b"Restart?[1:x0,2:xpi,3:y0....]\0" as *const u8 as *const ::core::ffi::c_char);
            scanf(
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut DirectionRestart,
            );
        }
    }
    FileFlag = 1 as ::core::ffi::c_int;
    MPI_Barrier(comm1);
    MPI_Bcast(
        &raw mut mesh1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_INT,
        0 as ::core::ffi::c_int,
        comm1,
    );
    MPI_Bcast(
        &raw mut DirectionRestart as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_INT,
        0 as ::core::ffi::c_int,
        comm1,
    );
    MPI_Bcast(
        &raw mut DirectionFlag as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_INT,
        0 as ::core::ffi::c_int,
        comm1,
    );
    let mut UUUU: dcomplex = dcomplex { r: 0., i: 0. };
    let mut U12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut U23: dcomplex = dcomplex { r: 0., i: 0. };
    let mut U34: dcomplex = dcomplex { r: 0., i: 0. };
    let mut U41: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Summesh: ::core::ffi::c_int = mesh1 * mesh1;
    let mut ABNumprocs: ::core::ffi::c_int = 0;
    ALLOCATE!(::core::ffi::c_int, Recvcount, numprocs);
    let mut myRecvcount: ::core::ffi::c_int = 0;
    if myid < Summesh % numprocs {
        'port_c_scope_29803: {
            ABNumprocs = Summesh / numprocs + 1 as ::core::ffi::c_int;
            myRecvcount = ABNumprocs;
        }
    } else {
        'port_c_scope_29804: {
            ABNumprocs = Summesh / numprocs;
            myRecvcount = ABNumprocs;
        }
    }
    MPI_Gather(
        &raw mut myRecvcount as *const ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_INT,
        Recvcount as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_INT,
        Host_ID,
        comm1,
    );
    MPI_Barrier(comm1);
    let mut BerryCproc: ::core::ffi::c_double = 0.;
    ALLOCATE!(::core::ffi::c_double, latticeChernprocLeft, ABNumprocs);
    ALLOCATE!(::core::ffi::c_double, latticeChernprocRight, ABNumprocs);
    let mut latticeChernLeft: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut latticeChernRight: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    if myid == Host_ID {
        'port_c_scope_29730: {
            latticeChernLeft = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(mesh1 as size_t)
                    .wrapping_mul(mesh1 as size_t),
            ) as *mut ::core::ffi::c_double;
            latticeChernRight = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(mesh1 as size_t)
                    .wrapping_mul(mesh1 as size_t),
            ) as *mut ::core::ffi::c_double;
        }
    }
    let mut A12: ::core::ffi::c_double = 0.;
    let mut A23: ::core::ffi::c_double = 0.;
    let mut A34: ::core::ffi::c_double = 0.;
    let mut A41: ::core::ffi::c_double = 0.;
    let mut Z2: [::core::ffi::c_double; 6] = [0.; 6];
    let mut Directionloop: ::core::ffi::c_int = 0;
    read_scfout(argv);
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_29697: {
            PRINTFF!(
                b"Error: \"Z2FH\" is available only for non-collinear cases.\n\0" as *const u8
                    as *const ::core::ffi::c_char
            );
            MPI_Finalize();
            return 0 as ::core::ffi::c_int;
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Recursion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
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
    s_vec[6 as ::core::ffi::c_int as usize] =
        b"Cluster2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[7 as ::core::ffi::c_int as usize] =
        b"Krylov\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if myid == Host_ID {
        'port_c_scope_29575: {
            printf(
                b" Previous eigenvalue solver = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                s_vec[(CGlobals::Solver - 1 as ::core::ffi::c_int) as usize],
            );
            printf(
                b" atomnum                    = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            printf(
                b" ChemP                      = %15.12f (Hartree)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP,
            );
            printf(
                b" E_Temp                     = %15.12f (K)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::E_Temp,
            );
            printf(
                b" Total_SpinS                = %15.12f (K)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::Total_SpinS,
            );
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] = b"collinear spin-unpolarized\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] = b"collinear spin-polarized\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"non-collinear\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if myid == Host_ID {
        'port_c_scope_29529: {
            printf(
                b" Spin treatment             = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                s_vec[CGlobals::SpinP_switch as usize],
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_29329: {
            printf(
                b"\n r-space primitive vector (Bohr)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  tv1=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  tv2=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  tv3=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b" k-space primitive vector (Bohr^-1)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  rtv1=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  rtv2=%10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            printf(
                b"  rtv3=%10.6f %10.6f %10.6f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
        }
    }
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut CGlobals::tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut CGlobals::tmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(CellV);
    if myid == Host_ID {
        'port_c_scope_29277: {
            printf(
                b"  Cell_Volume=%10.6f (Bohr^3)\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                Cell_Volume,
            );
        }
    }
    'port_c_scope_21443: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_29198: {
                Gabs[i as usize] = sqrt(
                    CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                        * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                        + CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize]
                            * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    arpo = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    fsize = 1 as ::core::ffi::c_int;
    'port_c_scope_21447: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_29139: {
                *MP.offset(i as isize) = fsize;
                fsize += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    fsize -= 1;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_29033: {
            spinsize = 1 as ::core::ffi::c_int;
            fsize2 = fsize;
            fsize3 = fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_29036: {
            spinsize = 2 as ::core::ffi::c_int;
            fsize2 = fsize;
            fsize3 = fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int
                + abs(floor(CGlobals::Total_SpinS) as ::core::ffi::c_int) * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_29039: {
            spinsize = 1 as ::core::ffi::c_int;
            fsize2 = 2 as ::core::ffi::c_int * fsize;
            fsize3 = 2 as ::core::ffi::c_int * fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons;
        }
    }
    Sop = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21451: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28906: {
                let fresh20 = &raw mut *Sop.offset(spin as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28908: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize4 + 2 as ::core::ffi::c_int {
                        'port_c_scope_28912: {
                            let fresh21 = &raw mut *(*Sop.offset(spin as isize)).offset(i as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28914: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize4 + 2 as ::core::ffi::c_int {
                                    'port_c_scope_28918: {
                                        (*(*(*Sop.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*Sop.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    Wk1 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21453: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28787: {
                let fresh22 = &raw mut *Wk1.offset(spin as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28789: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28793: {
                            let fresh23 = &raw mut *(*Wk1.offset(spin as isize)).offset(i as isize);
                            *fresh23 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28795: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28799: {
                                        (*(*(*Wk1.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*Wk1.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    Wk2 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21455: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28668: {
                let fresh24 = &raw mut *Wk2.offset(spin as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28670: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28674: {
                            let fresh25 = &raw mut *(*Wk2.offset(spin as isize)).offset(i as isize);
                            *fresh25 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28676: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28680: {
                                        (*(*(*Wk2.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*Wk2.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    Wk3 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21457: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28549: {
                let fresh26 = &raw mut *Wk3.offset(spin as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28551: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28555: {
                            let fresh27 = &raw mut *(*Wk3.offset(spin as isize)).offset(i as isize);
                            *fresh27 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28557: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28561: {
                                        (*(*(*Wk3.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*Wk3.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    Wk4 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21459: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28430: {
                let fresh28 = &raw mut *Wk4.offset(spin as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28432: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28436: {
                            let fresh29 = &raw mut *(*Wk4.offset(spin as isize)).offset(i as isize);
                            *fresh29 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28438: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28442: {
                                        (*(*(*Wk4.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*Wk4.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    WkR1 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21461: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28311: {
                let fresh30 = &raw mut *WkR1.offset(spin as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28313: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28317: {
                            let fresh31 =
                                &raw mut *(*WkR1.offset(spin as isize)).offset(i as isize);
                            *fresh31 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28319: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28323: {
                                        (*(*(*WkR1.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*WkR1.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    WkR2 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21463: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28192: {
                let fresh32 = &raw mut *WkR2.offset(spin as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28194: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28198: {
                            let fresh33 =
                                &raw mut *(*WkR2.offset(spin as isize)).offset(i as isize);
                            *fresh33 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28200: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28204: {
                                        (*(*(*WkR2.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*WkR2.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    WkR3 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21465: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_28073: {
                let fresh34 = &raw mut *WkR3.offset(spin as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28075: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_28079: {
                            let fresh35 =
                                &raw mut *(*WkR3.offset(spin as isize)).offset(i as isize);
                            *fresh35 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_28081: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_28085: {
                                        (*(*(*WkR3.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*WkR3.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    WkR4 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_21467: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27954: {
                let fresh36 = &raw mut *WkR4.offset(spin as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_27956: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_27960: {
                            let fresh37 =
                                &raw mut *(*WkR4.offset(spin as isize)).offset(i as isize);
                            *fresh37 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_27962: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_27966: {
                                        (*(*(*WkR4.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .r = 0.0f64;
                                        (*(*(*WkR4.offset(spin as isize)).offset(i as isize))
                                            .offset(j as isize))
                                        .i = 0.0f64;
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
    EigenVal1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21469: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27891: {
                let fresh38 = &raw mut *EigenVal1.offset(spin as isize);
                *fresh38 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27893: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenVal1.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenVal2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21471: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27828: {
                let fresh39 = &raw mut *EigenVal2.offset(spin as isize);
                *fresh39 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27830: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenVal2.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenVal3 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21473: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27765: {
                let fresh40 = &raw mut *EigenVal3.offset(spin as isize);
                *fresh40 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27767: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenVal3.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenVal4 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21475: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27702: {
                let fresh41 = &raw mut *EigenVal4.offset(spin as isize);
                *fresh41 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27704: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenVal4.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenValR1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21477: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27639: {
                let fresh42 = &raw mut *EigenValR1.offset(spin as isize);
                *fresh42 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27641: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenValR1.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenValR2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21479: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27576: {
                let fresh43 = &raw mut *EigenValR2.offset(spin as isize);
                *fresh43 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27578: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenValR2.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenValR3 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21481: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27513: {
                let fresh44 = &raw mut *EigenValR3.offset(spin as isize);
                *fresh44 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27515: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenValR3.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    EigenValR4 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21483: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_27450: {
                let fresh45 = &raw mut *EigenValR4.offset(spin as isize);
                *fresh45 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_27452: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        *(*EigenValR4.offset(spin as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    ipiv = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut INTEGER;
    work1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut dcomplex;
    work2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((fsize4 + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut dcomplex;
    hog2 = CGlobals::Valence_Electrons;
    let mut direction: ::core::ffi::c_int = 0;
    CGlobals::expOLP_HWF = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_21490: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 4 as ::core::ffi::c_int {
            'port_c_scope_27359: {
                let fresh46 = &raw mut *CGlobals::expOLP_HWF.offset(direction as isize);
                *fresh46 =
                    memoryAllocation_dcomplex(*CGlobals::expOLP_HWF.offset(direction as isize));
            }
            direction += 1;
        }
    }
    'port_c_scope_21491: {
        Directionloop = DirectionRestart;
        while Directionloop <= 6 as ::core::ffi::c_int {
            'port_c_scope_23390: {
                if DirectionFlag == 0 as ::core::ffi::c_int {
                    'port_c_scope_27324: {
                        if Directionloop == 1 as ::core::ffi::c_int {
                            'port_c_scope_27337: {
                                Directionloop = 2 as ::core::ffi::c_int;
                            }
                        }
                        if Directionloop == 3 as ::core::ffi::c_int {
                            'port_c_scope_27328: {
                                Directionloop = 4 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                if Directionloop == 1 as ::core::ffi::c_int
                    || Directionloop == 2 as ::core::ffi::c_int
                {
                    'port_c_scope_27302: {
                        n1 = 1 as ::core::ffi::c_int;
                        n2 = 2 as ::core::ffi::c_int;
                        n3 = 3 as ::core::ffi::c_int;
                    }
                }
                if Directionloop == 3 as ::core::ffi::c_int
                    || Directionloop == 4 as ::core::ffi::c_int
                {
                    'port_c_scope_27280: {
                        n1 = 2 as ::core::ffi::c_int;
                        n2 = 3 as ::core::ffi::c_int;
                        n3 = 1 as ::core::ffi::c_int;
                    }
                }
                if Directionloop == 5 as ::core::ffi::c_int
                    || Directionloop == 6 as ::core::ffi::c_int
                {
                    'port_c_scope_27258: {
                        n1 = 3 as ::core::ffi::c_int;
                        n2 = 1 as ::core::ffi::c_int;
                        n3 = 2 as ::core::ffi::c_int;
                    }
                }
                Nk[n1 as usize] = 1 as ::core::ffi::c_int;
                Nk[n2 as usize] = 2 as ::core::ffi::c_int * mesh1;
                Nk[n3 as usize] = mesh1;
                if n1 == 3 as ::core::ffi::c_int {
                    'port_c_scope_26974: {
                        setexpOLP(
                            1.0f64 / Nk[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(0 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            1.0f64 / Nk[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(1 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            -1.0f64 / Nk[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(2 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            -1.0f64 / Nk[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                } else if n1 == 2 as ::core::ffi::c_int {
                    'port_c_scope_26977: {
                        setexpOLP(
                            0.0f64,
                            0.0f64,
                            1.0f64 / Nk[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(0 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            1.0f64 / Nk[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(1 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            0.0f64,
                            -1.0f64 / Nk[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(2 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            -1.0f64 / Nk[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                } else {
                    'port_c_scope_26978: {
                        setexpOLP(
                            0.0f64,
                            1.0f64 / Nk[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(0 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            0.0f64,
                            1.0f64 / Nk[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(1 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            -1.0f64 / Nk[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            0.0f64,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(2 as ::core::ffi::c_int as isize),
                        );
                        setexpOLP(
                            0.0f64,
                            0.0f64,
                            -1.0f64 / Nk[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_double,
                            1 as ::core::ffi::c_int,
                            *CGlobals::expOLP_HWF.offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                }
                kg = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                let fresh47 = &raw mut *kg.offset(0 as ::core::ffi::c_int as isize);
                *fresh47 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(1 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_23401: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_26919: {
                            let fresh48 = &raw mut *kg.offset(i as isize);
                            *fresh48 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (Nk[i as usize] + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                d[n2 as usize] = 1.0f64 / Nk[n2 as usize] as ::core::ffi::c_double;
                d[n3 as usize] = 0.5f64 / Nk[n3 as usize] as ::core::ffi::c_double;
                'port_c_scope_23404: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= Nk[n3 as usize] {
                        *(*kg.offset(n3 as isize)).offset(j as isize) =
                            d[n3 as usize] * j as ::core::ffi::c_double;
                        j += 1;
                    }
                }
                i = 0 as ::core::ffi::c_int;
                'port_c_scope_23406: {
                    j = Nk[n2 as usize] / 2 as ::core::ffi::c_int;
                    while j > 0 as ::core::ffi::c_int {
                        'port_c_scope_26807: {
                            *(*kg.offset(n2 as isize)).offset(i as isize) =
                                -d[n2 as usize] * j as ::core::ffi::c_double;
                            i += 1;
                        }
                        j -= 1;
                    }
                }
                'port_c_scope_23407: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= Nk[n2 as usize] / 2 as ::core::ffi::c_int {
                        'port_c_scope_26765: {
                            *(*kg.offset(n2 as isize)).offset(i as isize) =
                                d[n2 as usize] * j as ::core::ffi::c_double;
                            i += 1;
                        }
                        j += 1;
                    }
                }
                if Directionloop % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                    'port_c_scope_26732: {
                        *(*kg.offset(n1 as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            -0.50000f64;
                    }
                } else {
                    'port_c_scope_26733: {
                        *(*kg.offset(n1 as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            0.00000f64;
                    }
                }
                latticeLeft = 0.0f64;
                latticeRight = 0.0f64;
                latticeprocLeft = 0.0f64;
                latticeprocRight = 0.0f64;
                'port_c_scope_23413: {
                    i3 = 0 as ::core::ffi::c_int;
                    while i3 < Nk[n1 as usize] {
                        'port_c_scope_24344: {
                            ABloop = 0 as ::core::ffi::c_int;
                            if Summesh % numprocs == 0 as ::core::ffi::c_int {
                                'port_c_scope_26635: {
                                    AB_knum0 = myid * ABNumprocs;
                                }
                            } else if myid < Summesh % numprocs {
                                'port_c_scope_26638: {
                                    AB_knum0 = myid * ABNumprocs;
                                }
                            } else if myid == Summesh % numprocs {
                                'port_c_scope_26641: {
                                    AB_knum0 = (ABNumprocs + 1 as ::core::ffi::c_int) * myid;
                                }
                            } else {
                                'port_c_scope_26642: {
                                    AB_knum0 = Summesh % numprocs + myid * ABNumprocs;
                                }
                            }
                            MPI_Barrier(comm1);
                            'port_c_scope_24348: {
                                AB_knum = AB_knum0;
                                while AB_knum < ABNumprocs + AB_knum0 {
                                    'port_c_scope_24352: {
                                        i1 = AB_knum % mesh1;
                                        i2 = (AB_knum - i1) / mesh1;
                                        k1[n2 as usize] =
                                            *(*kg.offset(n2 as isize)).offset(i1 as isize);
                                        k1[n3 as usize] =
                                            *(*kg.offset(n3 as isize)).offset(i2 as isize);
                                        k1[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k2[n2 as usize] = *(*kg.offset(n2 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                        k2[n3 as usize] =
                                            *(*kg.offset(n3 as isize)).offset(i2 as isize);
                                        k2[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k3[n2 as usize] = *(*kg.offset(n2 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                        k3[n3 as usize] = *(*kg.offset(n3 as isize))
                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize);
                                        k3[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k4[n2 as usize] =
                                            *(*kg.offset(n2 as isize)).offset(i1 as isize);
                                        k4[n3 as usize] = *(*kg.offset(n3 as isize))
                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize);
                                        k4[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        diag_flag = 0 as ::core::ffi::c_int;
                                        if myid == Host_ID {
                                            printf(
                                                b"Calculate Left  Area......... %d / %d\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                ABloop + 1 as ::core::ffi::c_int,
                                                ABNumprocs,
                                            );
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(0 as ::core::ffi::c_int as isize);
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            Wk1,
                                            Wk2,
                                            EigenVal1,
                                            EigenVal2,
                                        );
                                        if i1 == 0 as ::core::ffi::c_int
                                            && i2 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_26281: {
                                                Kramars_Pair(Wk1, EigenVal1, fsize);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                                Overlap_k1k2(
                                                    diag_flag,
                                                    &raw mut k1 as *mut ::core::ffi::c_double,
                                                    &raw mut k2 as *mut ::core::ffi::c_double,
                                                    spinsize,
                                                    fsize,
                                                    fsize2,
                                                    fsize3,
                                                    1 as ::core::ffi::c_int,
                                                    fsize4,
                                                    1 as ::core::ffi::c_int,
                                                    MP,
                                                    Sop,
                                                    Wk1,
                                                    Wk2,
                                                    EigenVal1,
                                                    EigenVal2,
                                                );
                                            }
                                        }
                                        if i1
                                            == Nk[n2 as usize] / 2 as ::core::ffi::c_int
                                                - 1 as ::core::ffi::c_int
                                            && i2 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_26214: {
                                                Kramars_Pair(Wk2, EigenVal2, fsize);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                                Overlap_k1k2(
                                                    diag_flag,
                                                    &raw mut k1 as *mut ::core::ffi::c_double,
                                                    &raw mut k2 as *mut ::core::ffi::c_double,
                                                    spinsize,
                                                    fsize,
                                                    fsize2,
                                                    fsize3,
                                                    1 as ::core::ffi::c_int,
                                                    fsize4,
                                                    1 as ::core::ffi::c_int,
                                                    MP,
                                                    Sop,
                                                    Wk1,
                                                    Wk2,
                                                    EigenVal1,
                                                    EigenVal2,
                                                );
                                            }
                                        }
                                        'port_c_scope_24373: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_26148: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U12.r = Cdet[spin as usize].r;
                                                    U12.i = Cdet[spin as usize].i;
                                                    A12 = atan2(U12.i, U12.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        diag_flag = 2 as ::core::ffi::c_int;
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                            &raw mut k3 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            Wk2,
                                            Wk3,
                                            EigenVal2,
                                            EigenVal3,
                                        );
                                        if i1
                                            == Nk[n2 as usize] / 2 as ::core::ffi::c_int
                                                - 1 as ::core::ffi::c_int
                                            && i2 == Nk[n3 as usize] - 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_26029: {
                                                Kramars_Pair(Wk3, EigenVal3, fsize);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                                Overlap_k1k2(
                                                    diag_flag,
                                                    &raw mut k2 as *mut ::core::ffi::c_double,
                                                    &raw mut k3 as *mut ::core::ffi::c_double,
                                                    spinsize,
                                                    fsize,
                                                    fsize2,
                                                    fsize3,
                                                    1 as ::core::ffi::c_int,
                                                    fsize4,
                                                    1 as ::core::ffi::c_int,
                                                    MP,
                                                    Sop,
                                                    Wk2,
                                                    Wk3,
                                                    EigenVal2,
                                                    EigenVal3,
                                                );
                                            }
                                        }
                                        'port_c_scope_24378: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_25963: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U23.r = Cdet[spin as usize].r;
                                                    U23.i = Cdet[spin as usize].i;
                                                    A23 = atan2(U23.i, U23.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        diag_flag = 2 as ::core::ffi::c_int;
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k3 as *mut ::core::ffi::c_double,
                                            &raw mut k4 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            Wk3,
                                            Wk4,
                                            EigenVal3,
                                            EigenVal4,
                                        );
                                        if i1 == 0 as ::core::ffi::c_int
                                            && i2 == Nk[n3 as usize] - 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25852: {
                                                Kramars_Pair(Wk4, EigenVal4, fsize);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                                Overlap_k1k2(
                                                    diag_flag,
                                                    &raw mut k3 as *mut ::core::ffi::c_double,
                                                    &raw mut k4 as *mut ::core::ffi::c_double,
                                                    spinsize,
                                                    fsize,
                                                    fsize2,
                                                    fsize3,
                                                    1 as ::core::ffi::c_int,
                                                    fsize4,
                                                    1 as ::core::ffi::c_int,
                                                    MP,
                                                    Sop,
                                                    Wk3,
                                                    Wk4,
                                                    EigenVal3,
                                                    EigenVal4,
                                                );
                                            }
                                        }
                                        'port_c_scope_24383: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_25786: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U34.r = Cdet[spin as usize].r;
                                                    U34.i = Cdet[spin as usize].i;
                                                    A34 = atan2(U34.i, U34.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        diag_flag = 3 as ::core::ffi::c_int;
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k4 as *mut ::core::ffi::c_double,
                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            Wk4,
                                            Wk1,
                                            EigenVal4,
                                            EigenVal1,
                                        );
                                        'port_c_scope_24387: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_25675: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U41.r = Cdet[spin as usize].r;
                                                    U41.i = Cdet[spin as usize].i;
                                                    A41 = atan2(U41.i, U41.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        UUUU = Cmul(Cmul(U12, U23), Cmul(U34, U41));
                                        BerryCproc = atan2(UUUU.i, UUUU.r);
                                        *latticeChernprocLeft.offset(ABloop as isize) =
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI;
                                        latticeprocLeft +=
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI;
                                        printf(
                                            b"<latticeChern %d > %f %f %f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Directionloop,
                                            k1[n2 as usize],
                                            k1[n3 as usize],
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI,
                                        );
                                        if myid == Host_ID {
                                            printf(
                                                b"Calculate Right Area......... %d / %d\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                ABloop + 1 as ::core::ffi::c_int,
                                                ABNumprocs,
                                            );
                                        }
                                        i1 = Nk[n2 as usize] - 1 as ::core::ffi::c_int - i1;
                                        k1[n2 as usize] =
                                            *(*kg.offset(n2 as isize)).offset(i1 as isize);
                                        k1[n3 as usize] =
                                            *(*kg.offset(n3 as isize)).offset(i2 as isize);
                                        k1[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k2[n2 as usize] = *(*kg.offset(n2 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                        k2[n3 as usize] =
                                            *(*kg.offset(n3 as isize)).offset(i2 as isize);
                                        k2[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k3[n2 as usize] = *(*kg.offset(n2 as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize);
                                        k3[n3 as usize] = *(*kg.offset(n3 as isize))
                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize);
                                        k3[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        k4[n2 as usize] =
                                            *(*kg.offset(n2 as isize)).offset(i1 as isize);
                                        k4[n3 as usize] = *(*kg.offset(n3 as isize))
                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize);
                                        k4[n1 as usize] =
                                            *(*kg.offset(n1 as isize)).offset(i3 as isize);
                                        if i1 == Nk[n2 as usize] - 1 as ::core::ffi::c_int
                                            && i2 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25147: {
                                                Time_Reverse(
                                                    Wk2, WkR1, EigenVal2, EigenValR1, fsize, fsize3,
                                                );
                                                Store_Wk(Wk1, WkR2, EigenVal1, EigenValR2, fsize3);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else if i1 == Nk[n2 as usize] / 2 as ::core::ffi::c_int
                                            && i2 == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25150: {
                                                Store_Wk(Wk2, WkR1, EigenVal2, EigenValR1, fsize3);
                                                Time_Reverse(
                                                    Wk1, WkR2, EigenVal1, EigenValR2, fsize, fsize3,
                                                );
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else if i2 == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25153: {
                                                Time_Reverse(
                                                    Wk1, WkR2, EigenVal1, EigenValR2, fsize, fsize3,
                                                );
                                                Time_Reverse(
                                                    Wk2, WkR1, EigenVal2, EigenValR1, fsize, fsize3,
                                                );
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else if i1 == Nk[n2 as usize] - 1 as ::core::ffi::c_int {
                                            'port_c_scope_25156: {
                                                diag_flag = 1 as ::core::ffi::c_int;
                                                Store_Wk(Wk1, WkR2, EigenVal1, EigenValR2, fsize3);
                                            }
                                        } else {
                                            'port_c_scope_25157: {
                                                diag_flag = 0 as ::core::ffi::c_int;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(0 as ::core::ffi::c_int as isize);
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            WkR1,
                                            WkR2,
                                            EigenValR1,
                                            EigenValR2,
                                        );
                                        'port_c_scope_24410: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_25041: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U12.r = Cdet[spin as usize].r;
                                                    U12.i = Cdet[spin as usize].i;
                                                    A12 = atan2(U12.i, U12.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        if i1 == Nk[n2 as usize] - 1 as ::core::ffi::c_int {
                                            'port_c_scope_24971: {
                                                Store_Wk(Wk4, WkR3, EigenVal4, EigenValR3, fsize3);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else if i2 == Nk[n3 as usize] - 1 as ::core::ffi::c_int {
                                            'port_c_scope_24974: {
                                                Time_Reverse(
                                                    Wk4, WkR3, EigenVal4, EigenValR3, fsize, fsize3,
                                                );
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24975: {
                                                diag_flag = 2 as ::core::ffi::c_int;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                            &raw mut k3 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            WkR2,
                                            WkR3,
                                            EigenValR2,
                                            EigenValR3,
                                        );
                                        'port_c_scope_24414: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_24864: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U23.r = Cdet[spin as usize].r;
                                                    U23.i = Cdet[spin as usize].i;
                                                    A23 = atan2(U23.i, U23.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        if i1 == Nk[n2 as usize] / 2 as ::core::ffi::c_int {
                                            'port_c_scope_24788: {
                                                Store_Wk(Wk3, WkR4, EigenVal3, EigenValR4, fsize3);
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else if i2 == Nk[n3 as usize] - 1 as ::core::ffi::c_int {
                                            'port_c_scope_24791: {
                                                Time_Reverse(
                                                    Wk3, WkR4, EigenVal3, EigenValR4, fsize, fsize3,
                                                );
                                                diag_flag = 3 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24792: {
                                                diag_flag = 2 as ::core::ffi::c_int;
                                            }
                                        }
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k3 as *mut ::core::ffi::c_double,
                                            &raw mut k4 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            WkR3,
                                            WkR4,
                                            EigenValR3,
                                            EigenValR4,
                                        );
                                        'port_c_scope_24418: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_24681: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U34.r = Cdet[spin as usize].r;
                                                    U34.i = Cdet[spin as usize].i;
                                                    A34 = atan2(U34.i, U34.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        diag_flag = 3 as ::core::ffi::c_int;
                                        CGlobals::expOLP = *CGlobals::expOLP_HWF
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        Overlap_k1k2(
                                            diag_flag,
                                            &raw mut k4 as *mut ::core::ffi::c_double,
                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                            spinsize,
                                            fsize,
                                            fsize2,
                                            fsize3,
                                            1 as ::core::ffi::c_int,
                                            fsize4,
                                            1 as ::core::ffi::c_int,
                                            MP,
                                            Sop,
                                            WkR4,
                                            WkR1,
                                            EigenValR4,
                                            EigenValR1,
                                        );
                                        'port_c_scope_24422: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < spinsize {
                                                'port_c_scope_24561: {
                                                    determinant(
                                                        spin,
                                                        hog2,
                                                        *Sop.offset(spin as isize),
                                                        ipiv,
                                                        work1,
                                                        work2,
                                                        &raw mut Cdet as *mut dcomplex,
                                                    );
                                                    U41.r = Cdet[spin as usize].r;
                                                    U41.i = Cdet[spin as usize].i;
                                                    A41 = atan2(U41.i, U41.r);
                                                }
                                                spin += 1;
                                            }
                                        }
                                        UUUU = Cmul(Cmul(U12, U23), Cmul(U34, U41));
                                        BerryCproc = atan2(UUUU.i, UUUU.r);
                                        *latticeChernprocRight.offset(ABloop as isize) =
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI;
                                        latticeprocRight +=
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI;
                                        printf(
                                            b"<latticeChern %d > %f %f %f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Directionloop,
                                            k1[n2 as usize],
                                            k1[n3 as usize],
                                            0.5f64 * (A12 + A23 + A34 + A41 - BerryCproc) / PI,
                                        );
                                        ABloop += 1;
                                    }
                                    AB_knum += 1;
                                }
                            }
                        }
                        i3 += 1;
                    }
                }
                ALLOCATE!(::core::ffi::c_int, displs, numprocs);
                let mut Rem: ::core::ffi::c_int = 0;
                let mut Remcount: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                *displs.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                Rem = Summesh % numprocs;
                'port_c_scope_23418: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= numprocs - 1 as ::core::ffi::c_int {
                        'port_c_scope_24251: {
                            if Remcount < Rem {
                                'port_c_scope_24254: {
                                    *displs.offset(i as isize) = *displs
                                        .offset((i - 1 as ::core::ffi::c_int) as isize)
                                        + Summesh / numprocs
                                        + 1 as ::core::ffi::c_int;
                                    Remcount += 1;
                                }
                            } else {
                                'port_c_scope_24255: {
                                    *displs.offset(i as isize) = *displs
                                        .offset((i - 1 as ::core::ffi::c_int) as isize)
                                        + Summesh / numprocs;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                MPI_Gatherv(
                    latticeChernprocLeft as *const ::core::ffi::c_void,
                    ABNumprocs,
                    MPI_DOUBLE,
                    latticeChernLeft as *mut ::core::ffi::c_void,
                    Recvcount as *const ::core::ffi::c_int,
                    displs as *const ::core::ffi::c_int,
                    MPI_DOUBLE,
                    Host_ID,
                    comm1,
                );
                MPI_Gatherv(
                    latticeChernprocRight as *const ::core::ffi::c_void,
                    ABNumprocs,
                    MPI_DOUBLE,
                    latticeChernRight as *mut ::core::ffi::c_void,
                    Recvcount as *const ::core::ffi::c_int,
                    displs as *const ::core::ffi::c_int,
                    MPI_DOUBLE,
                    Host_ID,
                    comm1,
                );
                DEALLOCATE!(displs);
                MPI_Barrier(comm1);
                MPI_Reduce(
                    &raw mut latticeprocLeft as *const ::core::ffi::c_void,
                    &raw mut latticeLeft as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    Host_ID,
                    comm1,
                );
                MPI_Reduce(
                    &raw mut latticeprocRight as *const ::core::ffi::c_void,
                    &raw mut latticeRight as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    MPI_DOUBLE,
                    MPI_SUM,
                    Host_ID,
                    comm1,
                );
                MPI_Barrier(comm1);
                if myid == Host_ID {
                    printf(
                        b"Direction %d Z2 = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Directionloop,
                        latticeLeft + latticeRight,
                    );
                }
                if myid == Host_ID {
                    'port_c_scope_24048: {
                        Z2[(Directionloop - 1 as ::core::ffi::c_int) as usize] =
                            latticeLeft + latticeRight;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_23437: {
                        if FileFlag == 1 as ::core::ffi::c_int {
                            'port_c_scope_23440: {
                                let mut Cfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
                                let mut Cplfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
                                let mut CdataFILE: [::core::ffi::c_char; 20] = [0; 20];
                                let mut CplFILE: [::core::ffi::c_char; 20] = [0; 20];
                                sprintf(
                                    &raw mut CdataFILE as *mut ::core::ffi::c_char,
                                    b"LCNum%d.dat\0" as *const u8 as *const ::core::ffi::c_char,
                                    Directionloop,
                                );
                                Cfp = fopen(
                                    &raw mut CdataFILE as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                sprintf(
                                    &raw mut CplFILE as *mut ::core::ffi::c_char,
                                    b"LCNum%d.pl\0" as *const u8 as *const ::core::ffi::c_char,
                                    Directionloop,
                                );
                                Cplfp = fopen(
                                    &raw mut CplFILE as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fprintf(
                                    Cfp,
                                    b"#LCNum:%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    Z2[(Directionloop - 1 as ::core::ffi::c_int) as usize],
                                );
                                fprintf(
                                    Cfp,
                                    b"#-1 point\n\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                'port_c_scope_23449: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < mesh1 {
                                        'port_c_scope_23862: {
                                            'port_c_scope_23863: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < mesh1 {
                                                    'port_c_scope_23867: {
                                                        if *latticeChernLeft
                                                            .offset((i * mesh1 + j) as isize)
                                                            < -0.99f64
                                                            && *latticeChernLeft
                                                                .offset((i * mesh1 + j) as isize)
                                                                > -1.01f64
                                                        {
                                                            fprintf(
                                                                Cfp,
                                                                b"%f %f %f\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                j as ::core::ffi::c_double
                                                                    * d[n2 as usize]
                                                                    - 0.5f64
                                                                    + 0.5f64 * d[n2 as usize],
                                                                i as ::core::ffi::c_double
                                                                    * d[n3 as usize]
                                                                    + 0.5f64 * d[n3 as usize],
                                                                *latticeChernLeft.offset(
                                                                    (i * mesh1 + j) as isize,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                'port_c_scope_23450: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < mesh1 {
                                        'port_c_scope_23743: {
                                            'port_c_scope_23744: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < mesh1 {
                                                    'port_c_scope_23748: {
                                                        if *latticeChernRight
                                                            .offset((i * mesh1 + j) as isize)
                                                            < -0.99f64
                                                            && *latticeChernRight
                                                                .offset((i * mesh1 + j) as isize)
                                                                > -1.01f64
                                                        {
                                                            fprintf(
                                                                Cfp,
                                                                b"%f %f %f\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (mesh1 - j)
                                                                    as ::core::ffi::c_double
                                                                    * d[n2 as usize]
                                                                    - 0.5f64 * d[n2 as usize],
                                                                i as ::core::ffi::c_double
                                                                    * d[n3 as usize]
                                                                    + 0.5f64 * d[n3 as usize],
                                                                *latticeChernRight.offset(
                                                                    (i * mesh1 + j) as isize,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                fprintf(
                                    Cfp,
                                    b"\n\n#red +1 point\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                'port_c_scope_23452: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < mesh1 {
                                        'port_c_scope_23620: {
                                            'port_c_scope_23621: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < mesh1 {
                                                    'port_c_scope_23625: {
                                                        if *latticeChernLeft
                                                            .offset((i * mesh1 + j) as isize)
                                                            > 0.99f64
                                                            && *latticeChernLeft
                                                                .offset((i * mesh1 + j) as isize)
                                                                < 1.01f64
                                                        {
                                                            fprintf(
                                                                Cfp,
                                                                b"%f %f %f\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                j as ::core::ffi::c_double
                                                                    * d[n2 as usize]
                                                                    - 0.5f64
                                                                    + 0.5f64 * d[n2 as usize],
                                                                i as ::core::ffi::c_double
                                                                    * d[n3 as usize]
                                                                    + 0.5f64 * d[n3 as usize],
                                                                *latticeChernLeft.offset(
                                                                    (i * mesh1 + j) as isize,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                'port_c_scope_23453: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < mesh1 {
                                        'port_c_scope_23500: {
                                            'port_c_scope_23501: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < mesh1 {
                                                    'port_c_scope_23505: {
                                                        if *latticeChernRight
                                                            .offset((i * mesh1 + j) as isize)
                                                            > 0.99f64
                                                            && *latticeChernRight
                                                                .offset((i * mesh1 + j) as isize)
                                                                < 1.01f64
                                                        {
                                                            fprintf(
                                                                Cfp,
                                                                b"%f %f %f\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (mesh1 - j)
                                                                    as ::core::ffi::c_double
                                                                    * d[n2 as usize]
                                                                    - 0.5f64 * d[n2 as usize],
                                                                i as ::core::ffi::c_double
                                                                    * d[n3 as usize]
                                                                    + 0.5f64 * d[n3 as usize],
                                                                *latticeChernRight.offset(
                                                                    (i * mesh1 + j) as isize,
                                                                ),
                                                            );
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                fprintf(
                                    Cplfp,
                                    b"set xrange[-0.5:0.5]\nset yrange[0:0.5]\nset xtics %f\nset ytics %f\nset grid\nset nokey\nplot \"LCNum%d.dat\" index 0 w p ps 4.0 pt 7 lt 3 title \"-1\",\"LCNum%d.dat\" index 1 w p ps 4.0 pt 7 lt 1 title \"+1\"\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    d[n2 as usize],
                                    d[n3 as usize],
                                    Directionloop,
                                    Directionloop,
                                );
                                fclose(Cfp);
                                fclose(Cplfp);
                            }
                        }
                    }
                }
                MPI_Barrier(comm1);
            }
            Directionloop += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_23367: {
            free(latticeChernLeft as *mut ::core::ffi::c_void);
            free(latticeChernRight as *mut ::core::ffi::c_void);
        }
    }
    DEALLOCATE!(latticeChernprocLeft);
    DEALLOCATE!(latticeChernprocRight);
    MPI_Barrier(comm1);
    if myid == Host_ID {
        'port_c_scope_22331: {
            if DirectionRestart == 1 as ::core::ffi::c_int {
                'port_c_scope_22334: {
                    let mut CZfp: *mut FILE = ::core::ptr::null_mut::<FILE>();
                    let mut ZFILE: [::core::ffi::c_char; 20] = [0; 20];
                    sprintf(
                        &raw mut ZFILE as *mut ::core::ffi::c_char,
                        b"Z2.dat\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    CZfp = fopen(
                        &raw mut ZFILE as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if DirectionFlag != 0 as ::core::ffi::c_int {
                        'port_c_scope_22893: {
                            printf(
                                b"Z2 invariant:(x0,xpi,y0,ypi,z0,zpi)=(%f,%f,%f,%f,%f,%f)\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                MOD2!(Z2[0 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[1 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[2 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[3 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[4 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[5 as ::core::ffi::c_int as usize]),
                            );
                        }
                    }
                    printf(
                        b"Z2 invariant:(nu0,nu1,nu2,nu3):(%d,%d,%d,%d)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        abs(round(
                            Z2[4 as ::core::ffi::c_int as usize]
                                + Z2[5 as ::core::ffi::c_int as usize],
                        ) as ::core::ffi::c_int
                            % 2 as ::core::ffi::c_int),
                        abs(
                            round(Z2[1 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                        abs(
                            round(Z2[3 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                        abs(
                            round(Z2[5 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                    );
                    if DirectionFlag != 0 as ::core::ffi::c_int {
                        'port_c_scope_22425: {
                            fprintf(
                                CZfp,
                                b"Z2 invariant:(x0,xpi,y0,ypi,z0,zpi)=(%f,%f,%f,%f,%f,%f)\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                MOD2!(Z2[0 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[1 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[2 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[3 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[4 as ::core::ffi::c_int as usize]),
                                MOD2!(Z2[5 as ::core::ffi::c_int as usize]),
                            );
                        }
                    }
                    fprintf(
                        CZfp,
                        b"Z2 invariant:(nu0,nu1,nu2,nu3):(%d,%d,%d,%d)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        abs(round(
                            Z2[4 as ::core::ffi::c_int as usize]
                                + Z2[5 as ::core::ffi::c_int as usize],
                        ) as ::core::ffi::c_int
                            % 2 as ::core::ffi::c_int),
                        abs(
                            round(Z2[1 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                        abs(
                            round(Z2[3 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                        abs(
                            round(Z2[5 as ::core::ffi::c_int as usize]) as ::core::ffi::c_int
                                % 2 as ::core::ffi::c_int,
                        ),
                    );
                    fclose(CZfp);
                }
            }
        }
    }
    DEALLOCATE!(Recvcount);
    'port_c_scope_21501: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 4 as ::core::ffi::c_int {
            'port_c_scope_22177: {
                'port_c_scope_22178: {
                    ct_AN = 1 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_22194: {
                            let mut TNO1: ::core::ffi::c_int =
                                *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_22196: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_22216: {
                                        'port_c_scope_22217: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < TNO1 {
                                                'port_c_scope_22241: {
                                                    free(
                                                        *(*(*(*CGlobals::expOLP_HWF
                                                            .offset(direction as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::expOLP_HWF.offset(direction as isize))
                                                .offset(ct_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::expOLP_HWF.offset(direction as isize))
                                    .offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ct_AN += 1;
                    }
                }
                free(*CGlobals::expOLP_HWF.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(CGlobals::expOLP_HWF as *mut ::core::ffi::c_void);
    CGlobals::expOLP_HWF = NULL.cast::<*mut *mut *mut *mut dcomplex>();
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_21505: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_22106: {
                'port_c_scope_22107: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize4 {
                        'port_c_scope_22122: {
                            free(*(*Sop.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Sop.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Sop as *mut ::core::ffi::c_void);
    'port_c_scope_21507: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21865: {
                'port_c_scope_21866: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_21958: {
                            free(*(*Wk1.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*Wk2.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*Wk3.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*Wk4.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*WkR1.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*WkR2.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*WkR3.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*WkR4.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Wk1.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*Wk2.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*Wk3.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*Wk4.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*WkR1.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*WkR2.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*WkR3.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*WkR4.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Wk1 as *mut ::core::ffi::c_void);
    free(Wk2 as *mut ::core::ffi::c_void);
    free(Wk3 as *mut ::core::ffi::c_void);
    free(Wk4 as *mut ::core::ffi::c_void);
    free(WkR1 as *mut ::core::ffi::c_void);
    free(WkR2 as *mut ::core::ffi::c_void);
    free(WkR3 as *mut ::core::ffi::c_void);
    free(WkR4 as *mut ::core::ffi::c_void);
    'port_c_scope_21516: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21707: {
                free(*EigenVal1.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenVal2.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenVal3.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenVal4.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenValR1.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenValR2.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenValR3.offset(spin as isize) as *mut ::core::ffi::c_void);
                free(*EigenValR4.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EigenVal1 as *mut ::core::ffi::c_void);
    free(EigenVal2 as *mut ::core::ffi::c_void);
    free(EigenVal3 as *mut ::core::ffi::c_void);
    free(EigenVal4 as *mut ::core::ffi::c_void);
    free(EigenValR1 as *mut ::core::ffi::c_void);
    free(EigenValR2 as *mut ::core::ffi::c_void);
    free(EigenValR3 as *mut ::core::ffi::c_void);
    free(EigenValR4 as *mut ::core::ffi::c_void);
    free(ipiv as *mut ::core::ffi::c_void);
    free(work1 as *mut ::core::ffi::c_void);
    free(work2 as *mut ::core::ffi::c_void);
    'port_c_scope_21528: {
        i = 0 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_21607: {
                free(*kg.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kg as *mut ::core::ffi::c_void);
    MPI_Barrier(comm1);
    dtime(&raw mut TEtime);
    printf(
        b" \nElapsed time = %lf (s) for myid=%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
        TEtime - TStime,
        myid,
    );
    fflush(CGlobals::stdout);
    MPI_Barrier(comm1);
    printf(
        b" \nThe calculation was finished normally in myid=%2d.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        myid,
    );
    fflush(CGlobals::stdout);
    MPI_Finalize();
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn Store_Wk(
    mut Wk1: *mut *mut *mut dcomplex,
    mut Wk2: *mut *mut *mut dcomplex,
    mut EigenVal1: *mut *mut ::core::ffi::c_double,
    mut EigenVal2: *mut *mut ::core::ffi::c_double,
    mut fsize3: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    'port_c_scope_21219: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_21223: {
                'port_c_scope_21224: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_21248: {
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .r = (*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .r;
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .i = (*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .i;
                        }
                        j += 1;
                    }
                }
                *(*EigenVal2.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    *(*EigenVal1.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize);
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn Time_Reverse(
    mut Wk1: *mut *mut *mut dcomplex,
    mut Wk2: *mut *mut *mut dcomplex,
    mut EigenVal1: *mut *mut ::core::ffi::c_double,
    mut EigenVal2: *mut *mut ::core::ffi::c_double,
    mut fsize: ::core::ffi::c_int,
    mut fsize3: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    'port_c_scope_20815: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_20819: {
                'port_c_scope_20820: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= fsize {
                        'port_c_scope_20844: {
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset((j + fsize) as isize))
                            .r = -(*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .r;
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset((j + fsize) as isize))
                            .i = (*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .i;
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .r = (*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset((j + fsize) as isize))
                            .r;
                            (*(*(*Wk2.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset(j as isize))
                            .i = -(*(*(*Wk1.offset(0 as ::core::ffi::c_int as isize))
                                .offset(i as isize))
                            .offset((j + fsize) as isize))
                            .i;
                        }
                        j += 1;
                    }
                }
                *(*EigenVal2.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    *(*EigenVal1.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize);
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn Kramars_Pair(
    mut Wk: *mut *mut *mut dcomplex,
    mut EigenVal: *mut *mut ::core::ffi::c_double,
    mut fsize: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    'port_c_scope_21001: {
        i = 1 as ::core::ffi::c_int;
        while i <= fsize {
            'port_c_scope_21005: {
                'port_c_scope_21006: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= fsize {
                        'port_c_scope_21036: {
                            (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize))
                                .offset((2 as ::core::ffi::c_int * i) as isize))
                            .offset(j as isize))
                            .r = (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize)).offset(
                                (2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset((j + fsize) as isize))
                            .r;
                            (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize))
                                .offset((2 as ::core::ffi::c_int * i) as isize))
                            .offset(j as isize))
                            .i = -(*(*(*Wk.offset(0 as ::core::ffi::c_int as isize)).offset(
                                (2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset((j + fsize) as isize))
                            .i;
                            (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize))
                                .offset((2 as ::core::ffi::c_int * i) as isize))
                            .offset((j + fsize) as isize))
                            .r = -(*(*(*Wk.offset(0 as ::core::ffi::c_int as isize)).offset(
                                (2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(j as isize))
                            .r;
                            (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize))
                                .offset((2 as ::core::ffi::c_int * i) as isize))
                            .offset((j + fsize) as isize))
                            .i = (*(*(*Wk.offset(0 as ::core::ffi::c_int as isize)).offset(
                                (2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize,
                            ))
                            .offset(j as isize))
                            .i;
                        }
                        j += 1;
                    }
                }
                *(*EigenVal.offset(0 as ::core::ffi::c_int as isize))
                    .offset((2 as ::core::ffi::c_int * i) as isize) = *(*EigenVal
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset((2 as ::core::ffi::c_int * i - 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn Overlap_Band(
    mut OLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut S: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut wanA: ::core::ffi::c_int = 0;
    static mut wanB: ::core::ffi::c_int = 0;
    static mut tnoA: ::core::ffi::c_int = 0;
    static mut tnoB: ::core::ffi::c_int = 0;
    static mut Anum: ::core::ffi::c_int = 0;
    static mut Bnum: ::core::ffi::c_int = 0;
    static mut NUM: ::core::ffi::c_int = 0;
    static mut GA_AN: ::core::ffi::c_int = 0;
    static mut LB_AN: ::core::ffi::c_int = 0;
    static mut GB_AN: ::core::ffi::c_int = 0;
    static mut l1: ::core::ffi::c_int = 0;
    static mut l2: ::core::ffi::c_int = 0;
    static mut l3: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut S1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut S2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kRn: ::core::ffi::c_double = 0.;
    static mut si: ::core::ffi::c_double = 0.;
    static mut co: ::core::ffi::c_double = 0.;
    static mut s: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_15629: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16198: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    S1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15633: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16147: {
                let fresh17 = &raw mut *S1.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    S2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15635: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16108: {
                let fresh18 = &raw mut *S2.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*S.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        NUM as ::core::ffi::c_double;
    'port_c_scope_15637: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_16047: {
                'port_c_scope_16048: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_16052: {
                            *(*S1.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*S2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15638: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_15767: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_15770: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_15774: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_15785: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_15789: {
                                        'port_c_scope_15790: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_15794: {
                                                    s = *(*(*(*OLP.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    *(*S1.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += s * co;
                                                    *(*S2.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += s * si;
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
    'port_c_scope_15639: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_15696: {
                'port_c_scope_15697: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_15701: {
                            (*(*S.offset(i as isize)).offset(j as isize)).r =
                                *(*S1.offset(i as isize)).offset(j as isize);
                            (*(*S.offset(i as isize)).offset(j as isize)).i =
                                *(*S2.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15640: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15660: {
                free(*S1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*S2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S1 as *mut ::core::ffi::c_void);
    free(S2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Hamiltonian_Band(
    mut RH: *mut *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut wanA: ::core::ffi::c_int = 0;
    static mut wanB: ::core::ffi::c_int = 0;
    static mut tnoA: ::core::ffi::c_int = 0;
    static mut tnoB: ::core::ffi::c_int = 0;
    static mut Anum: ::core::ffi::c_int = 0;
    static mut Bnum: ::core::ffi::c_int = 0;
    static mut NUM: ::core::ffi::c_int = 0;
    static mut GA_AN: ::core::ffi::c_int = 0;
    static mut LB_AN: ::core::ffi::c_int = 0;
    static mut GB_AN: ::core::ffi::c_int = 0;
    static mut l1: ::core::ffi::c_int = 0;
    static mut l2: ::core::ffi::c_int = 0;
    static mut l3: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kRn: ::core::ffi::c_double = 0.;
    static mut si: ::core::ffi::c_double = 0.;
    static mut co: ::core::ffi::c_double = 0.;
    static mut h: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_13408: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_13979: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    H1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_13412: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13928: {
                let fresh9 = &raw mut *H1.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_13414: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13889: {
                let fresh10 = &raw mut *H2.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*H.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        2.0f64 * NUM as ::core::ffi::c_double;
    'port_c_scope_13416: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_13826: {
                'port_c_scope_13827: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_13831: {
                            *(*H1.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_13417: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_13546: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_13549: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_13553: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_13564: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_13568: {
                                        'port_c_scope_13569: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_13573: {
                                                    h = *(*(*(*RH.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    *(*H1.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += h * co;
                                                    *(*H2.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += h * si;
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
    'port_c_scope_13418: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_13475: {
                'port_c_scope_13476: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_13480: {
                            (*(*H.offset(i as isize)).offset(j as isize)).r =
                                *(*H1.offset(i as isize)).offset(j as isize);
                            (*(*H.offset(i as isize)).offset(j as isize)).i =
                                *(*H2.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_13419: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13439: {
                free(*H1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*H2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    free(H2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Hamiltonian_Band_NC(
    mut RH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut IH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut wanA: ::core::ffi::c_int = 0;
    static mut wanB: ::core::ffi::c_int = 0;
    static mut tnoA: ::core::ffi::c_int = 0;
    static mut tnoB: ::core::ffi::c_int = 0;
    static mut Anum: ::core::ffi::c_int = 0;
    static mut Bnum: ::core::ffi::c_int = 0;
    static mut NUM: ::core::ffi::c_int = 0;
    static mut GA_AN: ::core::ffi::c_int = 0;
    static mut LB_AN: ::core::ffi::c_int = 0;
    static mut GB_AN: ::core::ffi::c_int = 0;
    static mut l1: ::core::ffi::c_int = 0;
    static mut l2: ::core::ffi::c_int = 0;
    static mut l3: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut H11r: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H11i: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H22r: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H22i: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H12r: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H12i: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kRn: ::core::ffi::c_double = 0.;
    static mut si: ::core::ffi::c_double = 0.;
    static mut co: ::core::ffi::c_double = 0.;
    static mut h: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_14070: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15535: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    H11r = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14074: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15484: {
                let fresh11 = &raw mut *H11r.offset(i as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H11i = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14076: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15445: {
                let fresh12 = &raw mut *H11i.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H22r = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14078: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15406: {
                let fresh13 = &raw mut *H22r.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H22i = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14080: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15367: {
                let fresh14 = &raw mut *H22i.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H12r = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14082: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15328: {
                let fresh15 = &raw mut *H12r.offset(i as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H12i = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14084: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15289: {
                let fresh16 = &raw mut *H12i.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*H.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        2.0f64 * NUM as ::core::ffi::c_double;
    'port_c_scope_14086: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_15178: {
                'port_c_scope_15179: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_15183: {
                            *(*H11r.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H11i.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H22r.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H22i.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H12r.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H12i.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_14087: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_14522: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_14525: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_14529: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_14540: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_14544: {
                                        'port_c_scope_14545: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_14549: {
                                                    *(*H11r.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += co
                                                        * *(*(*(*(*RH.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        - si * *(*(*(*(*IH.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*H11i.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += si
                                                        * *(*(*(*(*RH.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        + co * *(*(*(*(*IH.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*H22r.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += co
                                                        * *(*(*(*(*RH.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        - si * *(*(*(*(*IH.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*H22i.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += si
                                                        * *(*(*(*(*RH.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        + co * *(*(*(*(*IH.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*H12r.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += co
                                                        * *(*(*(*(*RH.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        - si * (*(*(*(*(*RH.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                            + *(*(*(*(*IH.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize));
                                                    *(*H12i.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) += si
                                                        * *(*(*(*(*RH.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                        + co * (*(*(*(*(*RH.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize)
                                                            + *(*(*(*(*IH.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize));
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
    'port_c_scope_14088: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_14286: {
                'port_c_scope_14287: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_14291: {
                            (*(*H.offset(i as isize)).offset(j as isize)).r =
                                *(*H11r.offset(i as isize)).offset(j as isize);
                            (*(*H.offset(i as isize)).offset(j as isize)).i =
                                *(*H11i.offset(i as isize)).offset(j as isize);
                            (*(*H.offset((i + NUM) as isize)).offset((j + NUM) as isize)).r =
                                *(*H22r.offset(i as isize)).offset(j as isize);
                            (*(*H.offset((i + NUM) as isize)).offset((j + NUM) as isize)).i =
                                *(*H22i.offset(i as isize)).offset(j as isize);
                            (*(*H.offset(i as isize)).offset((j + NUM) as isize)).r =
                                *(*H12r.offset(i as isize)).offset(j as isize);
                            (*(*H.offset(i as isize)).offset((j + NUM) as isize)).i =
                                *(*H12i.offset(i as isize)).offset(j as isize);
                            (*(*H.offset((j + NUM) as isize)).offset(i as isize)).r =
                                (*(*H.offset(i as isize)).offset((j + NUM) as isize)).r;
                            (*(*H.offset((j + NUM) as isize)).offset(i as isize)).i =
                                -(*(*H.offset(i as isize)).offset((j + NUM) as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_14089: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14263: {
                free(*H11r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H11r as *mut ::core::ffi::c_void);
    'port_c_scope_14091: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14233: {
                free(*H11i.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H11i as *mut ::core::ffi::c_void);
    'port_c_scope_14093: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14203: {
                free(*H22r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H22r as *mut ::core::ffi::c_void);
    'port_c_scope_14095: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14173: {
                free(*H22i.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H22i as *mut ::core::ffi::c_void);
    'port_c_scope_14097: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14143: {
                free(*H12r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H12r as *mut ::core::ffi::c_void);
    'port_c_scope_14099: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14111: {
                free(*H12i.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H12i as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Eigen_HH(
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
) {
    static mut ABSTOL: ::core::ffi::c_double = 1.0e-13f64;
    static mut ad: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut u: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut b1: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut p: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut q: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    static mut u1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut u2: dcomplex = dcomplex { r: 0., i: 0. };
    static mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut ss: dcomplex = dcomplex { r: 0., i: 0. };
    static mut D: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut E: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut uu: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut alphar: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut alphai: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut s1: ::core::ffi::c_double = 0.;
    static mut s2: ::core::ffi::c_double = 0.;
    static mut s3: ::core::ffi::c_double = 0.;
    static mut r: ::core::ffi::c_double = 0.;
    static mut sum: ::core::ffi::c_double = 0.;
    static mut ar: ::core::ffi::c_double = 0.;
    static mut ai: ::core::ffi::c_double = 0.;
    static mut br: ::core::ffi::c_double = 0.;
    static mut bi: ::core::ffi::c_double = 0.;
    static mut e: ::core::ffi::c_double = 0.;
    static mut a1: ::core::ffi::c_double = 0.;
    static mut a2: ::core::ffi::c_double = 0.;
    static mut a3: ::core::ffi::c_double = 0.;
    static mut a4: ::core::ffi::c_double = 0.;
    static mut a5: ::core::ffi::c_double = 0.;
    static mut a6: ::core::ffi::c_double = 0.;
    static mut b7: ::core::ffi::c_double = 0.;
    static mut r1: ::core::ffi::c_double = 0.;
    static mut r2: ::core::ffi::c_double = 0.;
    static mut r3: ::core::ffi::c_double = 0.;
    static mut x1: ::core::ffi::c_double = 0.;
    static mut x2: ::core::ffi::c_double = 0.;
    static mut xap: ::core::ffi::c_double = 0.;
    static mut bb: ::core::ffi::c_double = 0.;
    static mut bb1: ::core::ffi::c_double = 0.;
    static mut ui: ::core::ffi::c_double = 0.;
    static mut uj: ::core::ffi::c_double = 0.;
    static mut uij: ::core::ffi::c_double = 0.;
    static mut jj: ::core::ffi::c_int = 0;
    static mut jj1: ::core::ffi::c_int = 0;
    static mut jj2: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut ii: ::core::ffi::c_int = 0;
    static mut ll: ::core::ffi::c_int = 0;
    static mut i3: ::core::ffi::c_int = 0;
    static mut i2: ::core::ffi::c_int = 0;
    static mut j2: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut i1: ::core::ffi::c_int = 0;
    static mut j1: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut ik: ::core::ffi::c_int = 0;
    static mut jk: ::core::ffi::c_int = 0;
    static mut po1: ::core::ffi::c_int = 0;
    static mut nn: ::core::ffi::c_int = 0;
    static mut count: ::core::ffi::c_int = 0;
    static mut Stime: ::core::ffi::c_double = 0.;
    static mut Etime: ::core::ffi::c_double = 0.;
    static mut Stime1: ::core::ffi::c_double = 0.;
    static mut Etime1: ::core::ffi::c_double = 0.;
    static mut Stime2: ::core::ffi::c_double = 0.;
    static mut Etime2: ::core::ffi::c_double = 0.;
    static mut time1: ::core::ffi::c_double = 0.;
    static mut time2: ::core::ffi::c_double = 0.;
    n2 = n + 5 as ::core::ffi::c_int;
    ad = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_17135: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_19927: {
                let fresh19 = &raw mut *ad.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    b1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    u = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    uu = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    p = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    q = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    E = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphar = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    alphai = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_17145: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_19805: {
                *uu.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        printf(
            b"size n=%3d EVmax=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
            n,
            EVmax,
        );
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_17148: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_18619: {
                s1 = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r
                    * (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r
                    + (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i
                        * (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i;
                s2 = 0.0f64;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                    (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r;
                (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                    (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i;
                'port_c_scope_18624: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_19582: {
                            tmp1.r = (*(*ac.offset(i1 as isize)).offset(i as isize)).r;
                            tmp1.i = (*(*ac.offset(i1 as isize)).offset(i as isize)).i;
                            s2 += tmp1.r * tmp1.r + tmp1.i * tmp1.i;
                            (*u.offset(i1 as isize)).r = tmp1.r;
                            (*u.offset(i1 as isize)).i = tmp1.i;
                        }
                        i1 += 1;
                    }
                }
                s3 = fabs(s1 + s2);
                if ABSTOL
                    < fabs(
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                            .r,
                    ) + fabs(
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize))
                            .i,
                    )
                {
                    'port_c_scope_19489: {
                        if (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r < 0.0f64
                        {
                            s3 = sqrt(s3);
                        } else {
                            s3 = -sqrt(s3);
                        }
                    }
                } else {
                    'port_c_scope_19490: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) || i == n - 1 as ::core::ffi::c_int {
                    'port_c_scope_18629: {
                        ss.r = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r;
                        ss.i = (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i;
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r = s3;
                        (*(*ac.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i = 0.0f64;
                        (*(*ac.offset(i as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .r = s3;
                        (*(*ac.offset(i as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .i = 0.0f64;
                        (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r =
                            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).r - s3;
                        (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i =
                            (*u.offset((i + 1 as ::core::ffi::c_int) as isize)).i;
                        u1.r = s3 * s3 - ss.r * s3;
                        u1.i = -ss.i * s3;
                        u2.r = 2.0f64 * u1.r;
                        u2.i = 2.0f64 * u1.i;
                        e = u2.r / (u1.r * u1.r + u1.i * u1.i);
                        ar = e * u1.r;
                        ai = e * u1.i;
                        *alphar.offset(i as isize) = ar;
                        *alphai.offset(i as isize) = ai;
                        *uu.offset(i as isize) = u2.r;
                        (*b1.offset(i as isize)).r = ss.r - s3;
                        (*b1.offset(i as isize)).i = ss.i;
                        r = 0.0f64;
                        'port_c_scope_18651: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19020: {
                                    p1.r = 0.0f64;
                                    p1.i = 0.0f64;
                                    'port_c_scope_19023: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_19093: {
                                                p1.r += (*(*ac.offset(i1 as isize))
                                                    .offset(j as isize))
                                                .r * (*u.offset(j as isize)).r
                                                    - (*(*ac.offset(i1 as isize))
                                                        .offset(j as isize))
                                                    .i * (*u.offset(j as isize)).i;
                                                p1.i += (*(*ac.offset(i1 as isize))
                                                    .offset(j as isize))
                                                .r * (*u.offset(j as isize)).i
                                                    + (*(*ac.offset(i1 as isize))
                                                        .offset(j as isize))
                                                    .i * (*u.offset(j as isize)).r;
                                            }
                                            j += 1;
                                        }
                                    }
                                    (*p.offset(i1 as isize)).r = p1.r / u1.r;
                                    (*p.offset(i1 as isize)).i = p1.i / u1.r;
                                    r += (*u.offset(i1 as isize)).r * (*p.offset(i1 as isize)).r
                                        + (*u.offset(i1 as isize)).i * (*p.offset(i1 as isize)).i;
                                }
                                i1 += 1;
                            }
                        }
                        r = 0.5f64 * r / u2.r;
                        br = ar * r;
                        bi = -ai * r;
                        'port_c_scope_18655: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_18858: {
                                    tmp1.r = 0.5f64
                                        * ((*p.offset(i1 as isize)).r
                                            - (br * (*u.offset(i1 as isize)).r
                                                - bi * (*u.offset(i1 as isize)).i));
                                    tmp1.i = 0.5f64
                                        * ((*p.offset(i1 as isize)).i
                                            - (br * (*u.offset(i1 as isize)).i
                                                + bi * (*u.offset(i1 as isize)).r));
                                    (*q.offset(i1 as isize)).r = ar * tmp1.r - ai * tmp1.i;
                                    (*q.offset(i1 as isize)).i = ar * tmp1.i + ai * tmp1.r;
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_18656: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_18660: {
                                    tmp1.r = (*u.offset(i1 as isize)).r;
                                    tmp1.i = (*u.offset(i1 as isize)).i;
                                    tmp2.r = (*q.offset(i1 as isize)).r;
                                    tmp2.i = (*q.offset(i1 as isize)).i;
                                    'port_c_scope_18665: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_18669: {
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .r -= tmp1.r * (*q.offset(j1 as isize)).r
                                                    + tmp1.i * (*q.offset(j1 as isize)).i
                                                    + tmp2.r * (*u.offset(j1 as isize)).r
                                                    + tmp2.i * (*u.offset(j1 as isize)).i;
                                                (*(*ac.offset(i1 as isize)).offset(j1 as isize))
                                                    .i -= -tmp1.r * (*q.offset(j1 as isize)).i
                                                    + tmp1.i * (*q.offset(j1 as isize)).r
                                                    - tmp2.r * (*u.offset(j1 as isize)).i
                                                    + tmp2.i * (*u.offset(j1 as isize)).r;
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
            }
            i += 1;
        }
    }
    'port_c_scope_17149: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18548: {
                'port_c_scope_18549: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_18553: {
                            (*(*ad.offset(i as isize)).offset(j as isize)).r =
                                (*(*ac.offset(i as isize)).offset(j as isize)).r;
                            (*(*ad.offset(i as isize)).offset(j as isize)).i =
                                (*(*ac.offset(i as isize)).offset(j as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_18525: {
            dtime(&raw mut Etime);
            printf(
                b"T1   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_17152: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18464: {
                *D.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset(i as isize)).r;
                *E.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r;
            }
            i += 1;
        }
    }
    lapack_dstevx2(n as INTEGER, D, E, ko, ac);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_18110: {
            dtime(&raw mut Etime);
            printf(
                b"T2   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_17156: {
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17998: {
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize)).offset(i as isize)).i =
                    -(*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).r =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                (*(*ad.offset(i as isize)).offset((i - 1 as ::core::ffi::c_int) as isize)).i =
                    (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
            }
            i += 1;
        }
    }
    'port_c_scope_17157: {
        k = 1 as ::core::ffi::c_int;
        while k <= EVmax {
            'port_c_scope_17601: {
                'port_c_scope_17602: {
                    nn = 1 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_17606: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_17609: {
                                    tmp1.r = 0.0f64;
                                    tmp1.i = 0.0f64;
                                    'port_c_scope_17612: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_17821: {
                                                tmp1.r += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r - (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                                tmp1.i += (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .i * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .r + (*(*ad.offset((n - nn) as isize))
                                                    .offset(i as isize))
                                                .r * (*(*ac.offset(k as isize))
                                                    .offset(i as isize))
                                                .i;
                                            }
                                            i += 1;
                                        }
                                    }
                                    ss.r = (*alphar.offset((n - nn) as isize) * tmp1.r
                                        - *alphai.offset((n - nn) as isize) * tmp1.i)
                                        / *uu.offset((n - nn) as isize);
                                    ss.i = (*alphar.offset((n - nn) as isize) * tmp1.i
                                        + *alphai.offset((n - nn) as isize) * tmp1.r)
                                        / *uu.offset((n - nn) as isize);
                                    'port_c_scope_17615: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_17619: {
                                                (*(*ac.offset(k as isize)).offset(i as isize)).r -=
                                                    ss.r * (*(*ad.offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                    .r + ss.i
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i;
                                                (*(*ac.offset(k as isize)).offset(i as isize)).i -=
                                                    -ss.r
                                                        * (*(*ad.offset((n - nn) as isize))
                                                            .offset(i as isize))
                                                        .i
                                                        + ss.i
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                            }
                        }
                        nn += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_17578: {
            dtime(&raw mut Etime);
            printf(
                b"T4   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        dtime(&raw mut Stime);
    }
    'port_c_scope_17160: {
        j = 1 as ::core::ffi::c_int;
        while j <= EVmax {
            'port_c_scope_17416: {
                sum = 0.0f64;
                'port_c_scope_17418: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17498: {
                            sum += (*(*ac.offset(j as isize)).offset(i as isize)).r
                                * (*(*ac.offset(j as isize)).offset(i as isize)).r
                                + (*(*ac.offset(j as isize)).offset(i as isize)).i
                                    * (*(*ac.offset(j as isize)).offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_17420: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17424: {
                            (*(*ac.offset(j as isize)).offset(i as isize)).r =
                                (*(*ac.offset(j as isize)).offset(i as isize)).r * sum;
                            (*(*ac.offset(j as isize)).offset(i as isize)).i =
                                (*(*ac.offset(j as isize)).offset(i as isize)).i * sum;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_17354: {
            dtime(&raw mut Etime);
            printf(
                b"T5   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    'port_c_scope_17162: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17272: {
                'port_c_scope_17273: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_17277: {
                            tmp1 = *(*ac.offset(i as isize)).offset(j as isize);
                            tmp2 = *(*ac.offset(j as isize)).offset(i as isize);
                            *(*ac.offset(i as isize)).offset(j as isize) = tmp2;
                            *(*ac.offset(j as isize)).offset(i as isize) = tmp1;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_17163: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_17247: {
                free(*ad.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ad as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    free(u as *mut ::core::ffi::c_void);
    free(uu as *mut ::core::ffi::c_void);
    free(p as *mut ::core::ffi::c_void);
    free(q as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(E as *mut ::core::ffi::c_void);
    free(alphar as *mut ::core::ffi::c_void);
    free(alphai as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn lapack_dstevx2(
    mut N: INTEGER,
    mut D: *mut ::core::ffi::c_double,
    mut E: *mut ::core::ffi::c_double,
    mut W: *mut ::core::ffi::c_double,
    mut ev: *mut *mut dcomplex,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-12f64;
    let mut M: INTEGER = 0;
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut IFAIL: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    M = N;
    LDZ = N;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(LDZ as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(5 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul(5 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut INTEGER;
    IFAIL = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(N as size_t))
        as *mut INTEGER;
    dstevx_(
        JOBZ,
        RANGE,
        &raw mut N,
        D,
        E,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        W,
        Z,
        &raw mut LDZ,
        WORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    'port_c_scope_18173: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_18275: {
                'port_c_scope_18276: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_18280: {
                            (*(*ev.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                            .r = *Z.offset((i * N as ::core::ffi::c_int + j) as isize);
                            (*(*ev.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                            .i = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_18174: {
        i = N as ::core::ffi::c_int;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_18247: {
                *W.offset(i as isize) = *W.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_18231: {
            printf(
                b"\n error in dstevx_, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                INFO,
            );
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_18210: {
            printf(
                b"info=%d in dstevx_\n\0" as *const u8 as *const ::core::ffi::c_char,
                INFO,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    free(Z as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn determinant(
    mut spin: ::core::ffi::c_int,
    mut N: ::core::ffi::c_int,
    mut a: *mut *mut dcomplex,
    mut ipiv: *mut INTEGER,
    mut a1d: *mut dcomplex,
    mut work: *mut dcomplex,
    mut Cdet: *mut dcomplex,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut lda: INTEGER = 0;
    static mut info: INTEGER = 0;
    static mut lwork: INTEGER = 0;
    let mut Ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    lda = N as INTEGER;
    lwork = N as INTEGER;
    'port_c_scope_20023: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_20218: {
                'port_c_scope_20219: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_20223: {
                            *a1d.offset((j * N + i) as isize) = *(*a
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    zgetrf_(
        &raw mut N,
        &raw mut N,
        a1d,
        &raw mut lda,
        ipiv as *mut ::core::ffi::c_int,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_20185: {
            printf(
                b"ERROR in zgetrf_(), info=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    (*Cdet.offset(spin as isize)).r = 1.0f64;
    (*Cdet.offset(spin as isize)).i = 0.0f64;
    'port_c_scope_20028: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_20032: {
                Ctmp = *Cdet.offset(spin as isize);
                if *ipiv.offset(i as isize) != i + 1 as ::core::ffi::c_int {
                    'port_c_scope_20124: {
                        Ctmp.r = -Ctmp.r;
                        Ctmp.i = -Ctmp.i;
                    }
                }
                (*Cdet.offset(spin as isize)).r = Ctmp.r * (*a1d.offset((i * N + i) as isize)).r
                    - Ctmp.i * (*a1d.offset((i * N + i) as isize)).i;
                (*Cdet.offset(spin as isize)).i = Ctmp.r * (*a1d.offset((i * N + i) as isize)).i
                    + Ctmp.i * (*a1d.offset((i * N + i) as isize)).r;
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}
pub unsafe extern "C" fn LU_fact(mut n: ::core::ffi::c_int, mut a: *mut *mut dcomplex) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut w: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum: dcomplex = dcomplex { r: 0., i: 0. };
    'port_c_scope_20286: {
        k = 1 as ::core::ffi::c_int;
        while k <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_20290: {
                w = RCdiv(1.0f64, *(*a.offset(k as isize)).offset(k as isize));
                'port_c_scope_20292: {
                    i = k + 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_20296: {
                            *(*a.offset(i as isize)).offset(k as isize) =
                                Cmul(w, *(*a.offset(i as isize)).offset(k as isize));
                            'port_c_scope_20298: {
                                j = k + 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_20302: {
                                        *(*a.offset(i as isize)).offset(j as isize) = Csub(
                                            *(*a.offset(i as isize)).offset(j as isize),
                                            Cmul(
                                                *(*a.offset(i as isize)).offset(k as isize),
                                                *(*a.offset(k as isize)).offset(j as isize),
                                            ),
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
            k += 1;
        }
    };
}
pub unsafe extern "C" fn RCdiv(mut x: ::core::ffi::c_double, mut a: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    let mut xx: ::core::ffi::c_double = 0.;
    let mut yy: ::core::ffi::c_double = 0.;
    let mut w: ::core::ffi::c_double = 0.;
    xx = a.r;
    yy = a.i;
    w = xx * xx + yy * yy;
    c.r = x * a.r / w;
    c.i = -x * a.i / w;
    return c;
}
pub unsafe extern "C" fn Csub(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r - b.r;
    c.i = a.i - b.i;
    return c;
}
pub unsafe extern "C" fn Cmul(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r * b.r - a.i * b.i;
    c.i = a.i * b.r + a.r * b.i;
    return c;
}
pub unsafe extern "C" fn Cdiv(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = (a.r * b.r + a.i * b.i) / (b.r * b.r + b.i * b.i);
    c.i = (a.i * b.r - a.r * b.i) / (b.r * b.r + b.i * b.i);
    return c;
}
pub unsafe extern "C" fn Cross_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
    mut c: *mut ::core::ffi::c_double,
) {
    *c.offset(1 as ::core::ffi::c_int as isize) = *a.offset(2 as ::core::ffi::c_int as isize)
        * *b.offset(3 as ::core::ffi::c_int as isize)
        - *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *a.offset(3 as ::core::ffi::c_int as isize)
        * *b.offset(1 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    *c.offset(3 as ::core::ffi::c_int as isize) = *a.offset(1 as ::core::ffi::c_int as isize)
        * *b.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize);
}
pub unsafe extern "C" fn Dot_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut sum: ::core::ffi::c_double = 0.;
    sum = *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize)
        + *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    return sum;
}
unsafe extern "C" fn expOLP_Band(
    mut expOLP: *mut *mut *mut *mut dcomplex,
    mut T: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut dka: ::core::ffi::c_double,
    mut dkb: ::core::ffi::c_double,
    mut dkc: ::core::ffi::c_double,
    mut sign: ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut T1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut T2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut t: dcomplex = dcomplex { r: 0., i: 0. };
    let mut si2: ::core::ffi::c_double = 0.;
    let mut co2: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_9232: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_11000: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    T1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_9236: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_10949: {
                let fresh0 = &raw mut *T1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    T2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_9238: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_10909: {
                let fresh1 = &raw mut *T2.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*T.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        NUM as ::core::ffi::c_double;
    'port_c_scope_9240: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_10848: {
                'port_c_scope_10849: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_10853: {
                            *(*T1.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*T2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if sign as ::core::ffi::c_int == '-' as i32 {
        'port_c_scope_9457: {
            'port_c_scope_10452: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10456: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_10459: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_10463: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                    kRn = k1 * l1 as ::core::ffi::c_double
                                        + k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    kRn -= dka * l1 as ::core::ffi::c_double
                                        + dkb * l2 as ::core::ffi::c_double
                                        + dkc * l3 as ::core::ffi::c_double;
                                    si2 = sin(2.0f64 * PI * kRn);
                                    co2 = cos(2.0f64 * PI * kRn);
                                    'port_c_scope_10477: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_10481: {
                                                'port_c_scope_10482: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_10486: {
                                                            t = *(*(*(*expOLP
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *(*T1.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.r * co - t.i * si;
                                                            *(*T2.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.i * co + t.r * si;
                                                            *(*T1.offset((Bnum + j) as isize))
                                                                .offset((Anum + i) as isize) +=
                                                                t.r * co2 + t.i * si2;
                                                            *(*T2.offset((Bnum + j) as isize))
                                                                .offset((Anum + i) as isize) +=
                                                                t.i * co2 - t.r * si2;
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
        }
    } else if sign as ::core::ffi::c_int == '+' as i32 {
        'port_c_scope_9460: {
            'port_c_scope_10057: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10061: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_10064: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_10068: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                    kRn = k1 * l1 as ::core::ffi::c_double
                                        + k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    kRn += dka * l1 as ::core::ffi::c_double
                                        + dkb * l2 as ::core::ffi::c_double
                                        + dkc * l3 as ::core::ffi::c_double;
                                    si2 = sin(2.0f64 * PI * kRn);
                                    co2 = cos(2.0f64 * PI * kRn);
                                    'port_c_scope_10082: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_10086: {
                                                'port_c_scope_10087: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_10091: {
                                                            t = *(*(*(*expOLP
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *(*T1.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.r * co + t.i * si;
                                                            *(*T2.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) -=
                                                                t.i * co - t.r * si;
                                                            *(*T1.offset((Bnum + j) as isize))
                                                                .offset((Anum + i) as isize) +=
                                                                t.r * co2 - t.i * si2;
                                                            *(*T2.offset((Bnum + j) as isize))
                                                                .offset((Anum + i) as isize) -=
                                                                t.i * co2 + t.r * si2;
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
        }
    } else if sign as ::core::ffi::c_int == 'M' as i32 {
        'port_c_scope_9463: {
            'port_c_scope_9771: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_9775: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_9778: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_9782: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                    kRn = k1 * l1 as ::core::ffi::c_double
                                        + k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    'port_c_scope_9793: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_9797: {
                                                'port_c_scope_9798: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_9802: {
                                                            t = *(*(*(*expOLP
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *(*T1.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.r * co - t.i * si;
                                                            *(*T2.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.i * co + t.r * si;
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
        }
    } else if sign as ::core::ffi::c_int == 'P' as i32 {
        'port_c_scope_9466: {
            'port_c_scope_9467: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_9471: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_9474: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_9478: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                        .offset(LB_AN as isize);
                                    tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                    kRn = k1 * l1 as ::core::ffi::c_double
                                        + k2 * l2 as ::core::ffi::c_double
                                        + k3 * l3 as ::core::ffi::c_double;
                                    si = sin(2.0f64 * PI * kRn);
                                    co = cos(2.0f64 * PI * kRn);
                                    Bnum = *MP.offset(GB_AN as isize);
                                    'port_c_scope_9489: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_9493: {
                                                'port_c_scope_9494: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_9498: {
                                                            t = *(*(*(*expOLP
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *(*T1.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                t.r * co + t.i * si;
                                                            *(*T2.offset((Anum + i) as isize))
                                                                .offset((Bnum + j) as isize) +=
                                                                -t.i * co + t.r * si;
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
        }
    }
    if sign as ::core::ffi::c_int == '+' as i32 || sign as ::core::ffi::c_int == '-' as i32 {
        'port_c_scope_9298: {
            'port_c_scope_9372: {
                i = 1 as ::core::ffi::c_int;
                while i <= NUM {
                    'port_c_scope_9376: {
                        'port_c_scope_9377: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= NUM {
                                'port_c_scope_9381: {
                                    (*(*T.offset(i as isize)).offset(j as isize)).r =
                                        0.5f64 * *(*T1.offset(i as isize)).offset(j as isize);
                                    (*(*T.offset(i as isize)).offset(j as isize)).i =
                                        0.5f64 * *(*T2.offset(i as isize)).offset(j as isize);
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
        'port_c_scope_9299: {
            'port_c_scope_9300: {
                i = 1 as ::core::ffi::c_int;
                while i <= NUM {
                    'port_c_scope_9304: {
                        'port_c_scope_9305: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= NUM {
                                'port_c_scope_9309: {
                                    (*(*T.offset(i as isize)).offset(j as isize)).r =
                                        *(*T1.offset(i as isize)).offset(j as isize);
                                    (*(*T.offset(i as isize)).offset(j as isize)).i =
                                        *(*T2.offset(i as isize)).offset(j as isize);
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
    'port_c_scope_9243: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_9264: {
                free(*T1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*T2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(T1 as *mut ::core::ffi::c_void);
    free(T2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Overlap_k1k2(
    mut diag_flag: ::core::ffi::c_int,
    mut k1: *mut ::core::ffi::c_double,
    mut k2: *mut ::core::ffi::c_double,
    mut spinsize: ::core::ffi::c_int,
    mut fsize: ::core::ffi::c_int,
    mut fsize2: ::core::ffi::c_int,
    mut fsize3: ::core::ffi::c_int,
    mut calcBandMin: ::core::ffi::c_int,
    mut calcBandMax: ::core::ffi::c_int,
    mut calcOrderMax: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut Sop: *mut *mut *mut dcomplex,
    mut Wk1: *mut *mut *mut dcomplex,
    mut Wk2: *mut *mut *mut dcomplex,
    mut EigenVal1: *mut *mut ::core::ffi::c_double,
    mut EigenVal2: *mut *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut mu1: ::core::ffi::c_int = 0;
    let mut mu2: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut mn: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut recalc: [::core::ffi::c_int; 2] = [0; 2];
    let mut kpoints: [[::core::ffi::c_double; 4]; 2] = [[0.; 4]; 2];
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut tmp1r: ::core::ffi::c_double = 0.;
    let mut tmp1i: ::core::ffi::c_double = 0.;
    let mut tmp2r: ::core::ffi::c_double = 0.;
    let mut tmp2i: ::core::ffi::c_double = 0.;
    let mut tmp3r: ::core::ffi::c_double = 0.;
    let mut tmp3i: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut k1da: ::core::ffi::c_double = 0.;
    let mut k1db: ::core::ffi::c_double = 0.;
    let mut k1dc: ::core::ffi::c_double = 0.;
    let mut si1: ::core::ffi::c_double = 0.;
    let mut co1: ::core::ffi::c_double = 0.;
    let mut si2: ::core::ffi::c_double = 0.;
    let mut co2: ::core::ffi::c_double = 0.;
    let mut tmp2r1: ::core::ffi::c_double = 0.;
    let mut tmp2i1: ::core::ffi::c_double = 0.;
    let mut tmp2r2: ::core::ffi::c_double = 0.;
    let mut tmp2i2: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut dkx: ::core::ffi::c_double = 0.;
    let mut dky: ::core::ffi::c_double = 0.;
    let mut dkz: ::core::ffi::c_double = 0.;
    let mut dka: ::core::ffi::c_double = 0.;
    let mut dkb: ::core::ffi::c_double = 0.;
    let mut dkc: ::core::ffi::c_double = 0.;
    let mut k1x: ::core::ffi::c_double = 0.;
    let mut k1y: ::core::ffi::c_double = 0.;
    let mut k1z: ::core::ffi::c_double = 0.;
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut OLP_eigen_cut: ::core::ffi::c_double = 1.0e-12f64;
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut matrix1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut matrix2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut matrix3: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut opt: dcomplex = dcomplex { r: 0., i: 0. };
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    matrix1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    matrix2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    matrix3 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    let mut itype: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut zero: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    rwork = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * fsize2 - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(fsize3 as size_t),
    ) as *mut ::core::ffi::c_double;
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(fsize3 as size_t),
    ) as *mut ::core::ffi::c_double;
    S = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(fsize3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11932: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16912: {
                let fresh6 = &raw mut *S.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16914: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16918: {
                            (*(*S.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                            (*(*S.offset(i as isize)).offset(j as isize)).i = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(fsize3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11934: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16834: {
                let fresh7 = &raw mut *H.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16836: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16840: {
                            (*(*H.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                            (*(*H.offset(i as isize)).offset(j as isize)).i = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(fsize3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11936: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16755: {
                let fresh8 = &raw mut *C.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16757: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16761: {
                            (*(*C.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                            (*(*C.offset(i as isize)).offset(j as isize)).i = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    kpoints[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        *k1.offset(1 as ::core::ffi::c_int as isize);
    kpoints[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        *k1.offset(2 as ::core::ffi::c_int as isize);
    kpoints[0 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        *k1.offset(3 as ::core::ffi::c_int as isize);
    kpoints[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        *k2.offset(1 as ::core::ffi::c_int as isize);
    kpoints[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        *k2.offset(2 as ::core::ffi::c_int as isize);
    kpoints[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        *k2.offset(3 as ::core::ffi::c_int as isize);
    k1x = *k1.offset(1 as ::core::ffi::c_int as isize)
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + *k1.offset(2 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + *k1.offset(3 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    k1y = *k1.offset(1 as ::core::ffi::c_int as isize)
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + *k1.offset(2 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + *k1.offset(3 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    k1z = *k1.offset(1 as ::core::ffi::c_int as isize)
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + *k1.offset(2 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + *k1.offset(3 as ::core::ffi::c_int as isize)
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    dka =
        *k2.offset(1 as ::core::ffi::c_int as isize) - *k1.offset(1 as ::core::ffi::c_int as isize);
    dkb =
        *k2.offset(2 as ::core::ffi::c_int as isize) - *k1.offset(2 as ::core::ffi::c_int as isize);
    dkc =
        *k2.offset(3 as ::core::ffi::c_int as isize) - *k1.offset(3 as ::core::ffi::c_int as isize);
    dkx = dka * CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    dky = dka * CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    dkz = dka * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    if diag_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_16302: {
            recalc[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if diag_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16305: {
            recalc[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
    } else if diag_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_16308: {
            recalc[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if diag_flag == 3 as ::core::ffi::c_int {
        'port_c_scope_16311: {
            recalc[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
    }
    itype = 1 as ::core::ffi::c_int;
    lwork = -(1 as ::core::ffi::c_int);
    zhegv_(
        &raw mut itype,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut fsize2,
        matrix1,
        &raw mut fsize2,
        matrix2,
        &raw mut fsize2,
        NULL.cast::<::core::ffi::c_double>(),
        &raw mut opt,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    lwork = opt.r as ::core::ffi::c_int;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    'port_c_scope_11958: {
        ik = 0 as ::core::ffi::c_int;
        while ik < 2 as ::core::ffi::c_int {
            'port_c_scope_12876: {
                if recalc[ik as usize] != 0 {
                    'port_c_scope_12879: {
                        Overlap_Band(
                            CGlobals::OLP,
                            S,
                            MP,
                            kpoints[ik as usize][1 as ::core::ffi::c_int as usize],
                            kpoints[ik as usize][2 as ::core::ffi::c_int as usize],
                            kpoints[ik as usize][3 as ::core::ffi::c_int as usize],
                        );
                        'port_c_scope_12881: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinsize {
                                'port_c_scope_12885: {
                                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_13347: {
                                            Hamiltonian_Band_NC(
                                                CGlobals::Hks,
                                                CGlobals::iHks,
                                                H,
                                                MP,
                                                kpoints[ik as usize]
                                                    [1 as ::core::ffi::c_int as usize],
                                                kpoints[ik as usize]
                                                    [2 as ::core::ffi::c_int as usize],
                                                kpoints[ik as usize]
                                                    [3 as ::core::ffi::c_int as usize],
                                            );
                                        }
                                    } else {
                                        'port_c_scope_13348: {
                                            Hamiltonian_Band(
                                                *CGlobals::Hks.offset(spin as isize),
                                                H,
                                                MP,
                                                kpoints[ik as usize]
                                                    [1 as ::core::ffi::c_int as usize],
                                                kpoints[ik as usize]
                                                    [2 as ::core::ffi::c_int as usize],
                                                kpoints[ik as usize]
                                                    [3 as ::core::ffi::c_int as usize],
                                            );
                                        }
                                    }
                                    'port_c_scope_12887: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= fsize2 {
                                            'port_c_scope_13295: {
                                                'port_c_scope_13296: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= fsize2 {
                                                        'port_c_scope_13300: {
                                                            *matrix1.offset(
                                                                (i1 - 1 as ::core::ffi::c_int
                                                                    + (j1
                                                                        - 1 as ::core::ffi::c_int)
                                                                        * fsize2)
                                                                    as isize,
                                                            ) = *(*H.offset(i1 as isize))
                                                                .offset(j1 as isize);
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                                        'port_c_scope_13094: {
                                            'port_c_scope_13234: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_13238: {
                                                        'port_c_scope_13239: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_13243: {
                                                                    *matrix2
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int
                                                                                + (j1 - 1 as ::core::ffi::c_int) * fsize2) as isize,
                                                                        ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_13095: {
                                            'port_c_scope_13096: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize {
                                                    'port_c_scope_13100: {
                                                        'port_c_scope_13101: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize {
                                                                'port_c_scope_13105: {
                                                                    *matrix2
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int
                                                                                + (j1 - 1 as ::core::ffi::c_int) * fsize2) as isize,
                                                                        ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                                                    *matrix2
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int
                                                                                + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2) as isize,
                                                                        ) = zero;
                                                                    *matrix2
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int + fsize
                                                                                + (j1 - 1 as ::core::ffi::c_int) * fsize2) as isize,
                                                                        ) = zero;
                                                                    *matrix2
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int + fsize
                                                                                + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2) as isize,
                                                                        ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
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
                                    if ik != 0 {
                                        'port_c_scope_12891: {
                                            zhegv_(
                                                &raw mut itype,
                                                b"V\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                b"U\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                &raw mut fsize2,
                                                matrix1,
                                                &raw mut fsize2,
                                                matrix2,
                                                &raw mut fsize2,
                                                (*EigenVal2.offset(spin as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                work,
                                                &raw mut lwork,
                                                rwork,
                                                &raw mut info,
                                            );
                                            'port_c_scope_12995: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_12999: {
                                                        'port_c_scope_13000: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_13004: {
                                                                    *(*(*Wk2.offset(spin as isize)).offset(j1 as isize))
                                                                        .offset(i1 as isize) = *matrix1
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int
                                                                                + (j1 - 1 as ::core::ffi::c_int) * fsize2) as isize,
                                                                        );
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_12892: {
                                            zhegv_(
                                                &raw mut itype,
                                                b"V\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                b"U\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                &raw mut fsize2,
                                                matrix1,
                                                &raw mut fsize2,
                                                matrix2,
                                                &raw mut fsize2,
                                                (*EigenVal1.offset(spin as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                work,
                                                &raw mut lwork,
                                                rwork,
                                                &raw mut info,
                                            );
                                            'port_c_scope_12894: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_12898: {
                                                        'port_c_scope_12899: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_12903: {
                                                                    *(*(*Wk1.offset(spin as isize)).offset(j1 as isize))
                                                                        .offset(i1 as isize) = *matrix1
                                                                        .offset(
                                                                            (i1 - 1 as ::core::ffi::c_int
                                                                                + (j1 - 1 as ::core::ffi::c_int) * fsize2) as isize,
                                                                        );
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
                                }
                                spin += 1;
                            }
                        }
                    }
                }
            }
            ik += 1;
        }
    }
    free(work as *mut ::core::ffi::c_void);
    if calcBandMax > 0 as ::core::ffi::c_int
        && calcBandMin > 0 as ::core::ffi::c_int
        && calcBandMax >= calcBandMin
    {
        'port_c_scope_12107: {
            expOLP_Band(
                CGlobals::expOLP,
                H,
                MP,
                *k2.offset(1 as ::core::ffi::c_int as isize),
                *k2.offset(2 as ::core::ffi::c_int as isize),
                *k2.offset(3 as ::core::ffi::c_int as isize),
                dka,
                dkb,
                dkc,
                '-' as i32 as ::core::ffi::c_char,
            );
            'port_c_scope_12109: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_12113: {
                        let mut numBand: ::core::ffi::c_int =
                            calcBandMax - calcBandMin + 1 as ::core::ffi::c_int;
                        'port_c_scope_12115: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12753: {
                                    'port_c_scope_12754: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12758: {
                                                *matrix1.offset(
                                                    (j1 - 1 as ::core::ffi::c_int + mu1 * fsize)
                                                        as isize,
                                                ) = *(*(*Wk1.offset(spin as isize))
                                                    .offset((mu1 + calcBandMin) as isize))
                                                .offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                mu1 += 1;
                            }
                        }
                        'port_c_scope_12116: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= fsize {
                                'port_c_scope_12699: {
                                    'port_c_scope_12700: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12704: {
                                                *matrix2.offset(
                                                    (i1 - 1 as ::core::ffi::c_int
                                                        + (j1 - 1 as ::core::ffi::c_int) * fsize)
                                                        as isize,
                                                ) = *(*H.offset(i1 as isize)).offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        beta = zero;
                        zgemm_(
                            b"C\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut numBand,
                            &raw mut fsize,
                            &raw mut fsize,
                            &raw mut alpha,
                            matrix1,
                            &raw mut fsize,
                            matrix2,
                            &raw mut fsize,
                            &raw mut beta,
                            matrix3,
                            &raw mut numBand,
                        );
                        'port_c_scope_12119: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12601: {
                                    'port_c_scope_12602: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12606: {
                                                *matrix1.offset(
                                                    (j1 - 1 as ::core::ffi::c_int + mu1 * fsize)
                                                        as isize,
                                                ) = *(*(*Wk2.offset(spin as isize))
                                                    .offset((mu1 + calcBandMin) as isize))
                                                .offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                mu1 += 1;
                            }
                        }
                        zgemm_(
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            &raw mut numBand,
                            &raw mut numBand,
                            &raw mut fsize,
                            &raw mut alpha,
                            matrix3,
                            &raw mut numBand,
                            matrix1,
                            &raw mut fsize,
                            &raw mut beta,
                            matrix2,
                            &raw mut numBand,
                        );
                        'port_c_scope_12121: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12514: {
                                    'port_c_scope_12515: {
                                        mu2 = 0 as ::core::ffi::c_int;
                                        while mu2 < numBand {
                                            'port_c_scope_12519: {
                                                *(*(*Sop.offset(spin as isize)).offset(
                                                    (mu1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((mu2 + 1 as ::core::ffi::c_int) as isize) =
                                                    *matrix2.offset((mu1 + mu2 * numBand) as isize);
                                            }
                                            mu2 += 1;
                                        }
                                    }
                                }
                                mu1 += 1;
                            }
                        }
                        if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_12124: {
                                'port_c_scope_12125: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12450: {
                                            'port_c_scope_12451: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12455: {
                                                        *matrix1.offset(
                                                            (j1 - 1 as ::core::ffi::c_int
                                                                + mu1 * fsize)
                                                                as isize,
                                                        ) = *(*(*Wk1.offset(spin as isize))
                                                            .offset((mu1 + calcBandMin) as isize))
                                                        .offset((j1 + fsize) as isize);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        mu1 += 1;
                                    }
                                }
                                'port_c_scope_12126: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= fsize {
                                        'port_c_scope_12395: {
                                            'port_c_scope_12396: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12400: {
                                                        *matrix2.offset(
                                                            (i1 - 1 as ::core::ffi::c_int
                                                                + (j1 - 1 as ::core::ffi::c_int)
                                                                    * fsize)
                                                                as isize,
                                                        ) = *(*H.offset(i1 as isize))
                                                            .offset(j1 as isize);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                zgemm_(
                                    b"C\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut numBand,
                                    &raw mut fsize,
                                    &raw mut fsize,
                                    &raw mut alpha,
                                    matrix1,
                                    &raw mut fsize,
                                    matrix2,
                                    &raw mut fsize,
                                    &raw mut beta,
                                    matrix3,
                                    &raw mut numBand,
                                );
                                'port_c_scope_12128: {
                                    mu1 = 1 as ::core::ffi::c_int;
                                    while mu1 <= numBand {
                                        'port_c_scope_12302: {
                                            'port_c_scope_12303: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12307: {
                                                        *matrix1.offset(
                                                            (j1 - 1 as ::core::ffi::c_int
                                                                + (mu1 - 1 as ::core::ffi::c_int)
                                                                    * fsize)
                                                                as isize,
                                                        ) = *(*(*Wk2.offset(spin as isize))
                                                            .offset(mu1 as isize))
                                                        .offset((j1 + fsize) as isize);
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        mu1 += 1;
                                    }
                                }
                                'port_c_scope_12129: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12246: {
                                            'port_c_scope_12247: {
                                                mu2 = 0 as ::core::ffi::c_int;
                                                while mu2 < numBand {
                                                    'port_c_scope_12251: {
                                                        *matrix2.offset(
                                                            (mu1 + mu2 * numBand) as isize,
                                                        ) = *(*(*Sop.offset(spin as isize))
                                                            .offset(
                                                                (mu1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                        .offset(
                                                            (mu2 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                    }
                                                    mu2 += 1;
                                                }
                                            }
                                        }
                                        mu1 += 1;
                                    }
                                }
                                beta.r = 1.0f64;
                                zgemm_(
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut numBand,
                                    &raw mut numBand,
                                    &raw mut fsize,
                                    &raw mut alpha,
                                    matrix3,
                                    &raw mut numBand,
                                    matrix1,
                                    &raw mut fsize,
                                    &raw mut beta,
                                    matrix2,
                                    &raw mut numBand,
                                );
                                'port_c_scope_12132: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12136: {
                                            'port_c_scope_12137: {
                                                mu2 = 0 as ::core::ffi::c_int;
                                                while mu2 < numBand {
                                                    'port_c_scope_12141: {
                                                        *(*(*Sop.offset(spin as isize)).offset(
                                                            (mu1 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(
                                                            (mu2 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = *matrix2
                                                            .offset((mu1 + mu2 * numBand) as isize);
                                                    }
                                                    mu2 += 1;
                                                }
                                            }
                                        }
                                        mu1 += 1;
                                    }
                                }
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_11963: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12072: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    'port_c_scope_11965: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12042: {
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11967: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12011: {
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    free(matrix1 as *mut ::core::ffi::c_void);
    free(matrix2 as *mut ::core::ffi::c_void);
    free(matrix3 as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn setexpOLP(
    mut dka: ::core::ffi::c_double,
    mut dkb: ::core::ffi::c_double,
    mut dkc: ::core::ffi::c_double,
    mut calcOrderMax: ::core::ffi::c_int,
    mut expOLP: *mut *mut *mut *mut dcomplex,
) {
    let mut dkx: ::core::ffi::c_double = dka
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    let mut dky: ::core::ffi::c_double = dka
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    let mut dkz: ::core::ffi::c_double = dka
        * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + dkb * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + dkc * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    let mut ct_AN: ::core::ffi::c_int = 0;
    'port_c_scope_11045: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11049: {
                let mut phase: ::core::ffi::c_double = -(dkx
                    * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    + dky
                        * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                    + dkz
                        * *(*CGlobals::Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize));
                let mut co: ::core::ffi::c_double = cos(phase);
                let mut si: ::core::ffi::c_double = sin(phase);
                let mut tnoA: ::core::ffi::c_int = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                let mut h_AN: ::core::ffi::c_int = 0;
                'port_c_scope_11055: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_11059: {
                            let mut i1: ::core::ffi::c_int = 0;
                            'port_c_scope_11061: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 < tnoA {
                                    'port_c_scope_11065: {
                                        let mut Gh_AN: ::core::ffi::c_int = *(*CGlobals::natn
                                            .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        let mut tnoB: ::core::ffi::c_int =
                                            *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        let mut j1: ::core::ffi::c_int = 0;
                                        'port_c_scope_11069: {
                                            j1 = 0 as ::core::ffi::c_int;
                                            while j1 < tnoB {
                                                'port_c_scope_11073: {
                                                    let mut tmp3r: ::core::ffi::c_double = 0.;
                                                    let mut tmp3i: ::core::ffi::c_double = 0.;
                                                    let mut order: ::core::ffi::c_int = 0;
                                                    let mut fac: ::core::ffi::c_int =
                                                        1 as ::core::ffi::c_int;
                                                    let mut sw: ::core::ffi::c_int =
                                                        -(1 as ::core::ffi::c_int);
                                                    let mut dkxn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    let mut dkyn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    let mut dkzn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    'port_c_scope_11077: {
                                                        order = 0 as ::core::ffi::c_int;
                                                        while order <= calcOrderMax {
                                                            if sw == -(1 as ::core::ffi::c_int) {
                                                                tmp3r = *(*(*(*CGlobals::OLP
                                                                    .offset(ct_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize);
                                                                tmp3i = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                                fac *= -(1 as ::core::ffi::c_int);
                                                                sw = 1 as ::core::ffi::c_int;
                                                            } else {
                                                                dkxn *= dkx;
                                                                dkyn *= dky;
                                                                dkzn *= dkz;
                                                                fac *= order;
                                                                if sw == 1 as ::core::ffi::c_int {
                                                                    'port_c_scope_11319: {
                                                                        tmp3i
                                                                            += dkxn / fac as ::core::ffi::c_double
                                                                                * *(*(*(*(*(*CGlobals::OLPpo.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(ct_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize)
                                                                                + dkyn / fac as ::core::ffi::c_double
                                                                                    * *(*(*(*(*(*CGlobals::OLPpo.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(ct_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize)
                                                                                + dkzn / fac as ::core::ffi::c_double
                                                                                    * *(*(*(*(*(*CGlobals::OLPpo.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(ct_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize);
                                                                        sw =
                                                                            0 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_11320: {
                                                                        tmp3r
                                                                            += dkxn / fac as ::core::ffi::c_double
                                                                                * *(*(*(*(*(*CGlobals::OLPpo.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(ct_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize)
                                                                                + dkyn / fac as ::core::ffi::c_double
                                                                                    * *(*(*(*(*(*CGlobals::OLPpo.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(ct_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize)
                                                                                + dkzn / fac as ::core::ffi::c_double
                                                                                    * *(*(*(*(*(*CGlobals::OLPpo.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((order - 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(ct_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize);
                                                                        fac *= -(1
                                                                            as ::core::ffi::c_int);
                                                                        sw =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                            }
                                                            order += 1;
                                                        }
                                                    }
                                                    (*(*(*(*expOLP.offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                    .r = co * tmp3r - si * tmp3i;
                                                    (*(*(*(*expOLP.offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                    .i = co * tmp3i + si * tmp3r;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            ct_AN += 1;
        }
    };
}
unsafe extern "C" fn memoryAllocation_dcomplex(
    mut r#in: *mut *mut *mut *mut dcomplex,
) -> *mut *mut *mut *mut dcomplex {
    r#in = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let fresh2 = &raw mut *r#in.offset(0 as ::core::ffi::c_int as isize);
    *fresh2 = NULL.cast::<*mut *mut dcomplex>();
    'port_c_scope_11703: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11710: {
                let mut TNO1: ::core::ffi::c_int = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                let fresh3 = &raw mut *r#in.offset(ct_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(
                        (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut *mut *mut dcomplex;
                let mut h_AN: ::core::ffi::c_int = 0;
                'port_c_scope_11714: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_11718: {
                            let fresh4 =
                                &raw mut *(*r#in.offset(ct_AN as isize)).offset(h_AN as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul(TNO1 as size_t),
                            ) as *mut *mut dcomplex;
                            let mut TNO2: ::core::ffi::c_int = 0;
                            let mut Gh_AN: ::core::ffi::c_int =
                                *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                            TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                            let mut i: ::core::ffi::c_int = 0;
                            'port_c_scope_11724: {
                                i = 0 as ::core::ffi::c_int;
                                while i < TNO1 {
                                    'port_c_scope_11728: {
                                        let fresh5 = &raw mut *(*(*r#in.offset(ct_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh5 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(TNO2 as size_t),
                                        )
                                            as *mut dcomplex;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            ct_AN += 1;
        }
    }
    return r#in;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_predefined_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t,
        FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
    }
    pub static mut expOLP: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    pub static mut expOLP_HWF: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    pub(super) static mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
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
pub struct ompi_predefined_communicator_t {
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

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
