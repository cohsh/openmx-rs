// Original source: source/polB.c.
// /**********************************************************************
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
//      09/Sep/2019   Modified for efficiency and stability by Naoya Yamaguchi
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn atan2(__y: ::core::ffi::c_double, __x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn ceil(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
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

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const printout: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const dste_flag: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const AU2Mucm: ::core::ffi::c_double = 5721.52891433f64;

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
    let mut pol_abc: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Edpx: ::core::ffi::c_double = 0.;
    let mut Edpy: ::core::ffi::c_double = 0.;
    let mut Edpz: ::core::ffi::c_double = 0.;
    let mut Cdpx: ::core::ffi::c_double = 0.;
    let mut Cdpy: ::core::ffi::c_double = 0.;
    let mut Cdpz: ::core::ffi::c_double = 0.;
    let mut Cdpi: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Tdpx: ::core::ffi::c_double = 0.;
    let mut Tdpy: ::core::ffi::c_double = 0.;
    let mut Tdpz: ::core::ffi::c_double = 0.;
    let mut Bdpx: ::core::ffi::c_double = 0.;
    let mut Bdpy: ::core::ffi::c_double = 0.;
    let mut Bdpz: ::core::ffi::c_double = 0.;
    let mut Ptx: ::core::ffi::c_double = 0.;
    let mut Pty: ::core::ffi::c_double = 0.;
    let mut Ptz: ::core::ffi::c_double = 0.;
    let mut Pex: ::core::ffi::c_double = 0.;
    let mut Pey: ::core::ffi::c_double = 0.;
    let mut Pez: ::core::ffi::c_double = 0.;
    let mut Pcx: ::core::ffi::c_double = 0.;
    let mut Pcy: ::core::ffi::c_double = 0.;
    let mut Pcz: ::core::ffi::c_double = 0.;
    let mut Pbx: ::core::ffi::c_double = 0.;
    let mut Pby: ::core::ffi::c_double = 0.;
    let mut Pbz: ::core::ffi::c_double = 0.;
    let mut AbsD: ::core::ffi::c_double = 0.;
    let mut Pion0: ::core::ffi::c_double = 0.;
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
    let mut d: ::core::ffi::c_double = 0.;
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
    let mut Sop: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk1: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk2: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Wk3: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut comm1: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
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
    let mut ik1: ::core::ffi::c_int = 0;
    let mut ik2: ::core::ffi::c_int = 0;
    let mut ik3: ::core::ffi::c_int = 0;
    let mut ABloop: ::core::ffi::c_int = 0;
    let mut ABloop0: ::core::ffi::c_int = 0;
    let mut abcount: ::core::ffi::c_int = 0;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut psiAB: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut AB_Nk2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut AB_Nk3: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ABmesh2ID: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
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
        'port_c_scope_26080: {
            printf(
                b"\n******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"******************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" polB:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" code for calculating the electric polarization of bulk systems\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b" Copyright (C), 2006-2026,\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b" Fumiyuki Ishii, Naoya Yamaguchi and Taisuke Ozaki\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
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
    metal = 0 as ::core::ffi::c_int;
    read_scfout(argv);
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
        'port_c_scope_25951: {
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
        'port_c_scope_25907: {
            printf(
                b" Spin treatment             = %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                s_vec[CGlobals::SpinP_switch as usize],
            );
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
    'port_c_scope_20811: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_25851: {
                *MP.offset(i as isize) = fsize;
                fsize += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    fsize -= 1;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_25744: {
            spinsize = 1 as ::core::ffi::c_int;
            fsize2 = fsize;
            fsize3 = fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_25747: {
            spinsize = 2 as ::core::ffi::c_int;
            fsize2 = fsize;
            fsize3 = fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int
                + abs(floor(CGlobals::Total_SpinS) as ::core::ffi::c_int) * 2 as ::core::ffi::c_int
                + 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_25750: {
            spinsize = 1 as ::core::ffi::c_int;
            fsize2 = 2 as ::core::ffi::c_int * fsize;
            fsize3 = 2 as ::core::ffi::c_int * fsize + 2 as ::core::ffi::c_int;
            fsize4 = CGlobals::Valence_Electrons;
        }
    }
    Sop = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(spinsize as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_20815: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25627: {
                let fresh20 = &raw mut *Sop.offset(spin as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_25629: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_25633: {
                            let fresh21 = &raw mut *(*Sop.offset(spin as isize)).offset(i as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_25635: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_25639: {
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
    'port_c_scope_20817: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25508: {
                let fresh22 = &raw mut *Wk1.offset(spin as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_25510: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_25514: {
                            let fresh23 = &raw mut *(*Wk1.offset(spin as isize)).offset(i as isize);
                            *fresh23 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_25516: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_25520: {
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
    'port_c_scope_20819: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25389: {
                let fresh24 = &raw mut *Wk2.offset(spin as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_25391: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_25395: {
                            let fresh25 = &raw mut *(*Wk2.offset(spin as isize)).offset(i as isize);
                            *fresh25 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_25397: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_25401: {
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
    'port_c_scope_20821: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25270: {
                let fresh26 = &raw mut *Wk3.offset(spin as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_25272: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_25276: {
                            let fresh27 = &raw mut *(*Wk3.offset(spin as isize)).offset(i as isize);
                            *fresh27 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(fsize3 as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_25278: {
                                j = 0 as ::core::ffi::c_int;
                                while j < fsize3 {
                                    'port_c_scope_25282: {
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
    EigenVal1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(spinsize as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_20823: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25207: {
                let fresh28 = &raw mut *EigenVal1.offset(spin as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_25209: {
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
    'port_c_scope_20825: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25144: {
                let fresh29 = &raw mut *EigenVal2.offset(spin as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_25146: {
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
    'port_c_scope_20827: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_25081: {
                let fresh30 = &raw mut *EigenVal3.offset(spin as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(fsize3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_25083: {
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
    ipiv = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(fsize3 as size_t))
        as *mut INTEGER;
    work1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize3 as size_t)
            .wrapping_mul(fsize3 as size_t),
    ) as *mut dcomplex;
    work2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t))
        as *mut dcomplex;
    if myid == Host_ID {
        'port_c_scope_24842: {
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
        'port_c_scope_24791: {
            printf(
                b"  Cell_Volume=%10.6f (Bohr^3)\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                Cell_Volume,
            );
        }
    }
    'port_c_scope_20836: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_24712: {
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
    po = 0 as ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_24695: {
            printf(
                b"\n Specify the number of grids to discretize reciprocal a-, b-, and c-vectors\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    loop {
        'port_c_scope_24595: {
            if myid == Host_ID {
                'port_c_scope_24662: {
                    printf(b" (e.g 2 4 3)  \0" as *const u8 as *const ::core::ffi::c_char);
                    scanf(
                        b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                        (&raw mut Nk as *mut ::core::ffi::c_int)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut Nk as *mut ::core::ffi::c_int)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut Nk as *mut ::core::ffi::c_int)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                    );
                }
            }
            MPI_Bcast(
                &raw mut Nk as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                4 as ::core::ffi::c_int,
                MPI_INT,
                0 as ::core::ffi::c_int,
                comm1,
            );
            if 1 as ::core::ffi::c_int <= Nk[1 as ::core::ffi::c_int as usize]
                && 1 as ::core::ffi::c_int <= Nk[2 as ::core::ffi::c_int as usize]
                && 1 as ::core::ffi::c_int <= Nk[3 as ::core::ffi::c_int as usize]
            {
                po = 1 as ::core::ffi::c_int;
            } else {
                'port_c_scope_24605: {
                    if myid == Host_ID {
                        'port_c_scope_24608: {
                            printf(
                                b" The number of grids should be one or more\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    kg = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    let fresh31 = &raw mut *kg.offset(0 as ::core::ffi::c_int as isize);
    *fresh31 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_20842: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_24541: {
                let fresh32 = &raw mut *kg.offset(i as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((Nk[i as usize] + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_24528: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    'port_c_scope_20844: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_24413: {
                d = 1.0f64 / Nk[i as usize] as ::core::ffi::c_double;
                if myid == Host_ID {
                    'port_c_scope_24497: {
                        printf(b"   k%i \0" as *const u8 as *const ::core::ffi::c_char, i);
                    }
                }
                'port_c_scope_24416: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= Nk[i as usize] {
                        'port_c_scope_24432: {
                            *(*kg.offset(i as isize)).offset(j as isize) =
                                d * j as ::core::ffi::c_double;
                            if myid == Host_ID {
                                'port_c_scope_24436: {
                                    if j != Nk[i as usize] {
                                        printf(
                                            b"%10.5f \0" as *const u8 as *const ::core::ffi::c_char,
                                            *(*kg.offset(i as isize)).offset(j as isize),
                                        );
                                    }
                                }
                            }
                        }
                        j += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_24419: {
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
            }
            i += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_24400: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    if myid == Host_ID {
        'port_c_scope_24358: {
            printf(
                b"\n Specify the direction of polarization as reciprocal a-, b-, and c-vectors\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b" (e.g 0 0 1 )  \0" as *const u8 as *const ::core::ffi::c_char);
            scanf(
                b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut pflag as *mut ::core::ffi::c_int).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut pflag as *mut ::core::ffi::c_int).offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
                (&raw mut pflag as *mut ::core::ffi::c_int).offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_int,
            );
        }
    }
    MPI_Bcast(
        &raw mut pflag as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        4 as ::core::ffi::c_int,
        MPI_INT,
        0 as ::core::ffi::c_int,
        comm1,
    );
    kloop[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    kloop[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    kloop[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    kloop[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    kloop[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    kloop[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    kloop[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    kloop[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    kloop[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"a-axis\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"b-axis\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"c-axis\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    'port_c_scope_20860: {
        k = 1 as ::core::ffi::c_int;
        while k <= 3 as ::core::ffi::c_int {
            'port_c_scope_22309: {
                if pflag[k as usize] == 1 as ::core::ffi::c_int {
                    'port_c_scope_22312: {
                        CGlobals::expOLP = memoryAllocation_dcomplex(CGlobals::expOLP);
                        if k == 1 as ::core::ffi::c_int {
                            'port_c_scope_24148: {
                                setexpOLP(
                                    1.0f64
                                        / Nk[1 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_double,
                                    0.0f64,
                                    0.0f64,
                                    1 as ::core::ffi::c_int,
                                    CGlobals::expOLP,
                                );
                            }
                        } else if k == 2 as ::core::ffi::c_int {
                            'port_c_scope_24151: {
                                setexpOLP(
                                    0.0f64,
                                    1.0f64
                                        / Nk[2 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_double,
                                    0.0f64,
                                    1 as ::core::ffi::c_int,
                                    CGlobals::expOLP,
                                );
                            }
                        } else {
                            'port_c_scope_24152: {
                                setexpOLP(
                                    0.0f64,
                                    0.0f64,
                                    1.0f64
                                        / Nk[3 as ::core::ffi::c_int as usize]
                                            as ::core::ffi::c_double,
                                    1 as ::core::ffi::c_int,
                                    CGlobals::expOLP,
                                );
                            }
                        }
                        if myid == Host_ID {
                            'port_c_scope_24130: {
                                printf(
                                    b"  \ncalculating the polarization along the %s ....\n\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    s_vec[k as usize],
                                );
                            }
                        }
                        n1 = kloop[k as usize][1 as ::core::ffi::c_int as usize];
                        n2 = kloop[k as usize][2 as ::core::ffi::c_int as usize];
                        n3 = kloop[k as usize][3 as ::core::ffi::c_int as usize];
                        'port_c_scope_22319: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinsize {
                                'port_c_scope_24076: {
                                    sumpsi[spin as usize] = 0.0f64;
                                }
                                spin += 1;
                            }
                        }
                        AB_knum = 0 as ::core::ffi::c_int;
                        'port_c_scope_22321: {
                            ik2 = 0 as ::core::ffi::c_int;
                            while ik2 < Nk[n2 as usize] {
                                'port_c_scope_24037: {
                                    'port_c_scope_24038: {
                                        ik3 = 0 as ::core::ffi::c_int;
                                        while ik3 < Nk[n3 as usize] {
                                            'port_c_scope_24042: {
                                                AB_knum += 1;
                                            }
                                            ik3 += 1;
                                        }
                                    }
                                }
                                ik2 += 1;
                            }
                        }
                        AB_Nk2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(AB_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                        AB_Nk3 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(AB_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                        ABmesh2ID = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(AB_knum as size_t),
                        ) as *mut ::core::ffi::c_int;
                        psiAB = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(AB_knum as size_t),
                        ) as *mut ::core::ffi::c_double;
                        AB_knum = 0 as ::core::ffi::c_int;
                        'port_c_scope_22327: {
                            ik2 = 0 as ::core::ffi::c_int;
                            while ik2 < Nk[n2 as usize] {
                                'port_c_scope_23928: {
                                    'port_c_scope_23929: {
                                        ik3 = 0 as ::core::ffi::c_int;
                                        while ik3 < Nk[n3 as usize] {
                                            'port_c_scope_23933: {
                                                *psiAB.offset(AB_knum as isize) = 0.0f64;
                                                *AB_Nk2.offset(AB_knum as isize) = ik2;
                                                *AB_Nk3.offset(AB_knum as isize) = ik3;
                                                AB_knum += 1;
                                            }
                                            ik3 += 1;
                                        }
                                    }
                                }
                                ik2 += 1;
                            }
                        }
                        if myid == Host_ID {
                            'port_c_scope_23906: {
                                printf(
                                    b"  \nThe number of strings for Berry phase : AB mesh=%d\n\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    AB_knum,
                                );
                                fflush(CGlobals::stdout);
                            }
                        }
                        if AB_knum <= myid {
                            'port_c_scope_23786: {
                                S_knum = -(10 as ::core::ffi::c_int);
                                E_knum = -(100 as ::core::ffi::c_int);
                                num_ABloop0 = 1 as ::core::ffi::c_int;
                            }
                        } else if AB_knum <= numprocs {
                            'port_c_scope_23789: {
                                S_knum = myid;
                                E_knum = myid;
                                num_ABloop0 = 1 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_23790: {
                                tmp4 = AB_knum as ::core::ffi::c_double
                                    / numprocs as ::core::ffi::c_double;
                                num_ABloop0 = ceil(tmp4) as ::core::ffi::c_int;
                                S_knum = (myid as ::core::ffi::c_double * (tmp4 + 1.0e-12f64))
                                    as ::core::ffi::c_int;
                                E_knum = ((myid + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * (tmp4 + 1.0e-12f64))
                                    as ::core::ffi::c_int
                                    - 1 as ::core::ffi::c_int;
                                if myid == numprocs - 1 as ::core::ffi::c_int {
                                    E_knum = AB_knum - 1 as ::core::ffi::c_int;
                                }
                                if E_knum < 0 as ::core::ffi::c_int {
                                    E_knum = 0 as ::core::ffi::c_int;
                                }
                            }
                        }
                        'port_c_scope_22330: {
                            ABloop0 = 0 as ::core::ffi::c_int;
                            while ABloop0 < num_ABloop0 {
                                'port_c_scope_22838: {
                                    if myid == Host_ID {
                                        'port_c_scope_23746: {
                                            printf(
                                                b"  calculating the polarization along the %s .... %3d/%3d\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                s_vec[k as usize],
                                                ABloop0 + 1 as ::core::ffi::c_int,
                                                num_ABloop0,
                                            );
                                            fflush(CGlobals::stdout);
                                        }
                                    }
                                    ABloop = ABloop0 + S_knum;
                                    *arpo.offset(myid as isize) = -(1 as ::core::ffi::c_int);
                                    if S_knum <= ABloop && ABloop <= E_knum {
                                        *arpo.offset(myid as isize) = ABloop;
                                    }
                                    'port_c_scope_22843: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs {
                                            'port_c_scope_23675: {
                                                MPI_Bcast(
                                                    arpo.offset(ID as isize)
                                                        as *mut ::core::ffi::c_int
                                                        as *mut ::core::ffi::c_void,
                                                    1 as ::core::ffi::c_int,
                                                    MPI_INT,
                                                    ID,
                                                    comm1,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                    ABloop = *arpo.offset(myid as isize);
                                    'port_c_scope_22845: {
                                        ID = 0 as ::core::ffi::c_int;
                                        while ID < numprocs {
                                            'port_c_scope_23616: {
                                                if ABloop >= 0 as ::core::ffi::c_int {
                                                    'port_c_scope_23641: {
                                                        *ABmesh2ID.offset(ABloop as isize) = ID;
                                                    }
                                                }
                                                MPI_Bcast(
                                                    ABmesh2ID as *mut ::core::ffi::c_void,
                                                    AB_knum,
                                                    MPI_INT,
                                                    ID,
                                                    comm1,
                                                );
                                            }
                                            ID += 1;
                                        }
                                    }
                                    if 0 as ::core::ffi::c_int <= ABloop {
                                        'port_c_scope_22848: {
                                            i2 = *AB_Nk2.offset(ABloop as isize);
                                            i3 = *AB_Nk3.offset(ABloop as isize);
                                            'port_c_scope_22851: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin < spinsize {
                                                    'port_c_scope_23567: {
                                                        mulr[spin as usize] = 1.0f64;
                                                        muli[spin as usize] = 0.0f64;
                                                    }
                                                    spin += 1;
                                                }
                                            }
                                            'port_c_scope_22852: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 < Nk[n1 as usize] {
                                                    'port_c_scope_22899: {
                                                        k1[n1 as usize] = *(*kg
                                                            .offset(n1 as isize))
                                                        .offset(i1 as isize);
                                                        k1[n2 as usize] = *(*kg
                                                            .offset(n2 as isize))
                                                        .offset(i2 as isize);
                                                        k1[n3 as usize] = *(*kg
                                                            .offset(n3 as isize))
                                                        .offset(i3 as isize);
                                                        k2[n1 as usize] = *(*kg
                                                            .offset(n1 as isize))
                                                        .offset(
                                                            (i1 + 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                        k2[n2 as usize] = *(*kg
                                                            .offset(n2 as isize))
                                                        .offset(i2 as isize);
                                                        k2[n3 as usize] = *(*kg
                                                            .offset(n3 as isize))
                                                        .offset(i3 as isize);
                                                        if i1 == 0 as ::core::ffi::c_int {
                                                            diag_flag = 0 as ::core::ffi::c_int;
                                                        } else if i1
                                                            == Nk[n1 as usize]
                                                                - 1 as ::core::ffi::c_int
                                                        {
                                                            diag_flag = 3 as ::core::ffi::c_int;
                                                        } else {
                                                            diag_flag = 2 as ::core::ffi::c_int;
                                                        }
                                                        if i1 % 2 as ::core::ffi::c_int
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_23251: {
                                                                if i1
                                                                    != Nk[n1 as usize]
                                                                        - 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_23341: {
                                                                        Overlap_k1k2(
                                                                            diag_flag,
                                                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                                                            spinsize,
                                                                            fsize,
                                                                            fsize2,
                                                                            fsize3,
                                                                            fsize4,
                                                                            MP,
                                                                            Sop,
                                                                            Wk1,
                                                                            Wk2,
                                                                            EigenVal1,
                                                                            EigenVal2,
                                                                        );
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23342: {
                                                                        Overlap_k1k2(
                                                                            diag_flag,
                                                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                                                            spinsize,
                                                                            fsize,
                                                                            fsize2,
                                                                            fsize3,
                                                                            fsize4,
                                                                            MP,
                                                                            Sop,
                                                                            Wk1,
                                                                            Wk3,
                                                                            EigenVal1,
                                                                            EigenVal3,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_23252: {
                                                                if i1
                                                                    != Nk[n1 as usize]
                                                                        - 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_23255: {
                                                                        Overlap_k1k2(
                                                                            diag_flag,
                                                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                                                            spinsize,
                                                                            fsize,
                                                                            fsize2,
                                                                            fsize3,
                                                                            fsize4,
                                                                            MP,
                                                                            Sop,
                                                                            Wk2,
                                                                            Wk1,
                                                                            EigenVal2,
                                                                            EigenVal1,
                                                                        );
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23256: {
                                                                        Overlap_k1k2(
                                                                            diag_flag,
                                                                            &raw mut k1 as *mut ::core::ffi::c_double,
                                                                            &raw mut k2 as *mut ::core::ffi::c_double,
                                                                            spinsize,
                                                                            fsize,
                                                                            fsize2,
                                                                            fsize3,
                                                                            fsize4,
                                                                            MP,
                                                                            Sop,
                                                                            Wk2,
                                                                            Wk3,
                                                                            EigenVal2,
                                                                            EigenVal3,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        if i1 == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_23156: {
                                                                'port_c_scope_23157: {
                                                                    spin = 0 as ::core::ffi::c_int;
                                                                    while spin < spinsize {
                                                                        'port_c_scope_23161: {
                                                                            'port_c_scope_23162: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < fsize3 {
                                                                                    'port_c_scope_23166: {
                                                                                        'port_c_scope_23167: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < fsize3 {
                                                                                                'port_c_scope_23192: {
                                                                                                    *(*(*Wk3.offset(spin as isize)).offset(i as isize))
                                                                                                        .offset(j as isize) = *(*(*Wk1.offset(spin as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(j as isize);
                                                                                                }
                                                                                                j += 1;
                                                                                            }
                                                                                        }
                                                                                        *(*EigenVal3.offset(spin as isize)).offset(i as isize) = *(*EigenVal1
                                                                                            .offset(spin as isize))
                                                                                            .offset(i as isize);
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
                                                        'port_c_scope_22909: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin < spinsize {
                                                                'port_c_scope_22913: {
                                                                    po = 0 as ::core::ffi::c_int;
                                                                    i = 1 as ::core::ffi::c_int;
                                                                    loop {
                                                                        'port_c_scope_23099: {
                                                                            if CGlobals::ChemP
                                                                                < *(*EigenVal1
                                                                                    .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                                .offset(i as isize)
                                                                            {
                                                                                'port_c_scope_23114: {
                                                                                    po = 1 as ::core::ffi::c_int;
                                                                                    hos = i - 1 as ::core::ffi::c_int;
                                                                                }
                                                                            } else {
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                        if !(po == 0
                                                                            as ::core::ffi::c_int
                                                                            && i <= fsize2)
                                                                        {
                                                                            break;
                                                                        }
                                                                    }
                                                                    if CGlobals::SpinP_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23064: {
                                                                            hog2 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if CGlobals::SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23067: {
                                                                            hog2 = CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if CGlobals::SpinP_switch
                                                                        == 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23070: {
                                                                            hog2 =
                                                                                CGlobals::Valence_Electrons;
                                                                        }
                                                                    }
                                                                    if CGlobals::SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23054: {
                                                                            hog2 = hos;
                                                                        }
                                                                    }
                                                                    if hog2 != hos {
                                                                        'port_c_scope_23043: {
                                                                            metal = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    if metal
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23032: {
                                                                            printf(
                                                                                b"Metallic !! \n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                    }
                                                                    determinant(
                                                                        spin,
                                                                        hog2,
                                                                        *Sop.offset(spin as isize),
                                                                        ipiv,
                                                                        work1,
                                                                        work2,
                                                                        &raw mut Cdet
                                                                            as *mut dcomplex,
                                                                    );
                                                                    tmpr = mulr[spin as usize]
                                                                        * Cdet[spin as usize].r
                                                                        - muli[spin as usize]
                                                                            * Cdet[spin as usize].i;
                                                                    tmpi = mulr[spin as usize]
                                                                        * Cdet[spin as usize].i
                                                                        + muli[spin as usize]
                                                                            * Cdet[spin as usize].r;
                                                                    mulr[spin as usize] = tmpr;
                                                                    muli[spin as usize] = tmpi;
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                            'port_c_scope_22853: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin < spinsize {
                                                    'port_c_scope_22857: {
                                                        psi = atan2(
                                                            muli[spin as usize],
                                                            mulr[spin as usize],
                                                        );
                                                        *psiAB.offset(ABloop as isize) += psi;
                                                    }
                                                    spin += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                ABloop0 += 1;
                            }
                        }
                        MPI_Barrier(comm1);
                        ABloop = 0 as ::core::ffi::c_int;
                        'port_c_scope_22333: {
                            ik2 = 0 as ::core::ffi::c_int;
                            while ik2 < Nk[n2 as usize] {
                                'port_c_scope_22755: {
                                    'port_c_scope_22756: {
                                        ik3 = 0 as ::core::ffi::c_int;
                                        while ik3 < Nk[n3 as usize] {
                                            'port_c_scope_22760: {
                                                ID1 = *ABmesh2ID.offset(ABloop as isize);
                                                MPI_Bcast(
                                                    psiAB.offset(ABloop as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    1 as ::core::ffi::c_int,
                                                    MPI_DOUBLE,
                                                    ID1,
                                                    comm1,
                                                );
                                                ABloop += 1;
                                            }
                                            ik3 += 1;
                                        }
                                    }
                                }
                                ik2 += 1;
                            }
                        }
                        MPI_Barrier(comm1);
                        AB_knum = 0 as ::core::ffi::c_int;
                        let mut re: ::core::ffi::c_double = 0.0f64;
                        let mut im: ::core::ffi::c_double = 0.0f64;
                        'port_c_scope_22337: {
                            ik2 = 0 as ::core::ffi::c_int;
                            while ik2 < Nk[n2 as usize] {
                                'port_c_scope_22687: {
                                    'port_c_scope_22688: {
                                        ik3 = 0 as ::core::ffi::c_int;
                                        while ik3 < Nk[n3 as usize] {
                                            'port_c_scope_22692: {
                                                let mut phase: ::core::ffi::c_double =
                                                    *psiAB.offset(AB_knum as isize);
                                                re += cos(phase);
                                                im += sin(phase);
                                                AB_knum += 1;
                                            }
                                            ik3 += 1;
                                        }
                                    }
                                }
                                ik2 += 1;
                            }
                        }
                        let mut phase0: ::core::ffi::c_double = atan2(im, re);
                        AB_knum = 0 as ::core::ffi::c_int;
                        'port_c_scope_22340: {
                            ik2 = 0 as ::core::ffi::c_int;
                            while ik2 < Nk[n2 as usize] {
                                'port_c_scope_22585: {
                                    'port_c_scope_22586: {
                                        ik3 = 0 as ::core::ffi::c_int;
                                        while ik3 < Nk[n3 as usize] {
                                            'port_c_scope_22590: {
                                                let mut phase: ::core::ffi::c_double =
                                                    *psiAB.offset(AB_knum as isize);
                                                if phase > phase0 + PI {
                                                    'port_c_scope_22642: {
                                                        phase -= 2.0f64 * PI;
                                                    }
                                                }
                                                if phase <= phase0 - PI {
                                                    'port_c_scope_22615: {
                                                        phase += 2.0f64 * PI;
                                                    }
                                                }
                                                sumpsi[0 as ::core::ffi::c_int as usize] += phase;
                                                AB_knum += 1;
                                            }
                                            ik3 += 1;
                                        }
                                    }
                                }
                                ik2 += 1;
                            }
                        }
                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_22455: {
                                pol_abc[k as usize] = -2.0f64
                                    * sumpsi[0 as ::core::ffi::c_int as usize]
                                    / (2.0f64
                                        * PI
                                        * (Nk[n2 as usize] * Nk[n3 as usize])
                                            as ::core::ffi::c_double);
                            }
                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_22458: {
                                pol_abc[k as usize] = -sumpsi[0 as ::core::ffi::c_int as usize]
                                    / (2.0f64
                                        * PI
                                        * (Nk[n2 as usize] * Nk[n3 as usize])
                                            as ::core::ffi::c_double);
                            }
                        } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_22461: {
                                pol_abc[k as usize] = -sumpsi[0 as ::core::ffi::c_int as usize]
                                    / (2.0f64
                                        * PI
                                        * (Nk[n2 as usize] * Nk[n3 as usize])
                                            as ::core::ffi::c_double);
                            }
                        }
                        'port_c_scope_22342: {
                            ct_AN = 1 as ::core::ffi::c_int;
                            while ct_AN <= CGlobals::atomnum {
                                'port_c_scope_22360: {
                                    let mut TNO1: ::core::ffi::c_int =
                                        *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                    'port_c_scope_22362: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                            'port_c_scope_22378: {
                                                'port_c_scope_22379: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < TNO1 {
                                                        'port_c_scope_22399: {
                                                            free(
                                                                *(*(*CGlobals::expOLP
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
                                                    *(*CGlobals::expOLP.offset(ct_AN as isize))
                                                        .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*CGlobals::expOLP.offset(ct_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                ct_AN += 1;
                            }
                        }
                        free(CGlobals::expOLP as *mut ::core::ffi::c_void);
                        CGlobals::expOLP = NULL.cast::<*mut *mut *mut dcomplex>();
                    }
                }
            }
            k += 1;
        }
    }
    Edpx = -AU2Debye
        * (pol_abc[1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            + pol_abc[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            + pol_abc[3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]);
    Edpy = -AU2Debye
        * (pol_abc[1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            + pol_abc[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            + pol_abc[3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]);
    Edpz = -AU2Debye
        * (pol_abc[1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            + pol_abc[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            + pol_abc[3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]);
    Cdpx = CGlobals::dipole_moment_core[1 as ::core::ffi::c_int as usize];
    Cdpy = CGlobals::dipole_moment_core[2 as ::core::ffi::c_int as usize];
    Cdpz = CGlobals::dipole_moment_core[3 as ::core::ffi::c_int as usize];
    Bdpx = CGlobals::dipole_moment_background[1 as ::core::ffi::c_int as usize];
    Bdpy = CGlobals::dipole_moment_background[2 as ::core::ffi::c_int as usize];
    Bdpz = CGlobals::dipole_moment_background[3 as ::core::ffi::c_int as usize];
    Tdpx = Cdpx + Edpx + Bdpx;
    Tdpy = Cdpy + Edpy + Bdpy;
    Tdpz = Cdpz + Edpz + Bdpz;
    AbsD = sqrt(Tdpx * Tdpx + Tdpy * Tdpy + Tdpz * Tdpz);
    Tdpx = Cdpx + Edpx + Bdpx;
    Tdpy = Cdpy + Edpy + Bdpy;
    Tdpz = Cdpz + Edpz + Bdpz;
    Ptx = AU2Mucm * Tdpx / Cell_Volume / AU2Debye;
    Pty = AU2Mucm * Tdpy / Cell_Volume / AU2Debye;
    Ptz = AU2Mucm * Tdpz / Cell_Volume / AU2Debye;
    Pbx = AU2Mucm * Bdpx / Cell_Volume / AU2Debye;
    Pby = AU2Mucm * Bdpy / Cell_Volume / AU2Debye;
    Pbz = AU2Mucm * Bdpz / Cell_Volume / AU2Debye;
    Pex = AU2Mucm * Edpx / Cell_Volume / AU2Debye;
    Pey = AU2Mucm * Edpy / Cell_Volume / AU2Debye;
    Pez = AU2Mucm * Edpz / Cell_Volume / AU2Debye;
    Pcx = AU2Mucm * Cdpx / Cell_Volume / AU2Debye;
    Pcy = AU2Mucm * Cdpy / Cell_Volume / AU2Debye;
    Pcz = AU2Mucm * Cdpz / Cell_Volume / AU2Debye;
    AbsD = sqrt(Tdpx * Tdpx + Tdpy * Tdpy + Tdpz * Tdpz);
    if myid == Host_ID {
        'port_c_scope_21363: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"              Electric dipole  (Debye) : Berry phase         \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Absolute dipole moment %17.8f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                AbsD,
            );
            printf(
                b"               Background        Core             Electron          Total\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Dx     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Bdpx,
                Cdpx,
                Edpx,
                Tdpx,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Dy     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Bdpy,
                Cdpy,
                Edpy,
                Tdpy,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Dz     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Bdpz,
                Cdpz,
                Edpz,
                Tdpz,
            );
            fflush(CGlobals::stdout);
            printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            if metal == 1 as ::core::ffi::c_int {
                'port_c_scope_21734: {
                    printf(
                        b"\n ##!! Warning!! The system may be metallic! Result is not correct!  \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            printf(
                b"\n***************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"              Electric polarization (muC/cm^2) : Berry phase          \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"***************************************************************\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"               Background        Core             Electron          Total\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Px     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Pbx,
                Pcx,
                Pex,
                Ptx,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Py     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Pby,
                Pcy,
                Pey,
                Pty,
            );
            fflush(CGlobals::stdout);
            printf(
                b" Pz     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Pbz,
                Pcz,
                Pez,
                Ptz,
            );
            fflush(CGlobals::stdout);
            printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"\n********************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"  Note: Bulk electric polarization has arbitrariness of eRi/Omega.    \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"********************************************************************\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b" (muC/cm^2)         R1                R2                R3\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            let mut Parbs: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
            'port_c_scope_21405: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_21522: {
                        'port_c_scope_21523: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_21527: {
                                    Parbs[i as usize][j as usize] = AU2Mucm
                                        * CGlobals::tv[(i + 1 as ::core::ffi::c_int) as usize]
                                            [(j + 1 as ::core::ffi::c_int) as usize]
                                        / Cell_Volume;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            printf(
                b" eRix/Omega   %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Parbs[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize],
                Parbs[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize],
                Parbs[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize],
            );
            fflush(CGlobals::stdout);
            printf(
                b" eRiy/Omega   %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Parbs[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                Parbs[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                Parbs[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
            );
            fflush(CGlobals::stdout);
            printf(
                b" eRiz/Omega   %17.8f %17.8f %17.8f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Parbs[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                Parbs[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                Parbs[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
            );
            fflush(CGlobals::stdout);
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_20892: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21307: {
                'port_c_scope_21308: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_21323: {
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
    'port_c_scope_20894: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21249: {
                'port_c_scope_21250: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_21265: {
                            free(*(*Wk1.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Wk1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Wk1 as *mut ::core::ffi::c_void);
    'port_c_scope_20896: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21191: {
                'port_c_scope_21192: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_21207: {
                            free(*(*Wk2.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Wk2.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Wk2 as *mut ::core::ffi::c_void);
    'port_c_scope_20898: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21132: {
                'port_c_scope_21133: {
                    i = 0 as ::core::ffi::c_int;
                    while i < fsize3 {
                        'port_c_scope_21148: {
                            free(*(*Wk3.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Wk3.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Wk3 as *mut ::core::ffi::c_void);
    'port_c_scope_20900: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21102: {
                free(*EigenVal1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EigenVal1 as *mut ::core::ffi::c_void);
    'port_c_scope_20902: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21072: {
                free(*EigenVal2.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EigenVal2 as *mut ::core::ffi::c_void);
    'port_c_scope_20904: {
        spin = 0 as ::core::ffi::c_int;
        while spin < spinsize {
            'port_c_scope_21040: {
                free(*EigenVal3.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EigenVal3 as *mut ::core::ffi::c_void);
    free(ipiv as *mut ::core::ffi::c_void);
    free(work1 as *mut ::core::ffi::c_void);
    free(work2 as *mut ::core::ffi::c_void);
    'port_c_scope_20909: {
        i = 0 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_20989: {
                free(*kg.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kg as *mut ::core::ffi::c_void);
    MPI_Barrier(comm1);
    dtime(&raw mut TEtime);
    if myid == Host_ID {
        'port_c_scope_20922: {
            printf(
                b" \nElapsed time = %lf (s) for myid=%3d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                TEtime - TStime,
                myid,
            );
            fflush(CGlobals::stdout);
            printf(
                b" \nThe calculation was finished normally in myid=%2d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
            );
            fflush(CGlobals::stdout);
        }
    }
    MPI_Finalize();
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn Overlap_k1k2(
    mut diag_flag: ::core::ffi::c_int,
    mut k1: *mut ::core::ffi::c_double,
    mut k2: *mut ::core::ffi::c_double,
    mut spinsize: ::core::ffi::c_int,
    mut fsize: ::core::ffi::c_int,
    mut fsize2: ::core::ffi::c_int,
    mut fsize3: ::core::ffi::c_int,
    mut fsize4: ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
    mut Sop: *mut *mut *mut dcomplex,
    mut Wk1: *mut *mut *mut dcomplex,
    mut Wk2: *mut *mut *mut dcomplex,
    mut EigenVal1: *mut *mut ::core::ffi::c_double,
    mut EigenVal2: *mut *mut ::core::ffi::c_double,
) {
    let mut calcBandMin: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut calcBandMax: ::core::ffi::c_int = fsize4;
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
    'port_c_scope_11930: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16915: {
                let fresh6 = &raw mut *S.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16917: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16921: {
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
    'port_c_scope_11932: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16837: {
                let fresh7 = &raw mut *H.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16839: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16843: {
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
    'port_c_scope_11934: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_16758: {
                let fresh8 = &raw mut *C.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(fsize3 as size_t),
                ) as *mut dcomplex;
                'port_c_scope_16760: {
                    j = 0 as ::core::ffi::c_int;
                    while j < fsize3 {
                        'port_c_scope_16764: {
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
        'port_c_scope_16305: {
            recalc[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if diag_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_16308: {
            recalc[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
    } else if diag_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_16311: {
            recalc[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            recalc[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if diag_flag == 3 as ::core::ffi::c_int {
        'port_c_scope_16314: {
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
    'port_c_scope_11956: {
        ik = 0 as ::core::ffi::c_int;
        while ik < 2 as ::core::ffi::c_int {
            'port_c_scope_12879: {
                if recalc[ik as usize] != 0 {
                    'port_c_scope_12882: {
                        Overlap_Band(
                            CGlobals::OLP,
                            S,
                            MP,
                            kpoints[ik as usize][1 as ::core::ffi::c_int as usize],
                            kpoints[ik as usize][2 as ::core::ffi::c_int as usize],
                            kpoints[ik as usize][3 as ::core::ffi::c_int as usize],
                        );
                        'port_c_scope_12884: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin < spinsize {
                                'port_c_scope_12888: {
                                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                        'port_c_scope_13350: {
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
                                        'port_c_scope_13351: {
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
                                    'port_c_scope_12890: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= fsize2 {
                                            'port_c_scope_13298: {
                                                'port_c_scope_13299: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= fsize2 {
                                                        'port_c_scope_13303: {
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
                                        'port_c_scope_13097: {
                                            'port_c_scope_13237: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_13241: {
                                                        'port_c_scope_13242: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_13246: {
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
                                        'port_c_scope_13098: {
                                            'port_c_scope_13099: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize {
                                                    'port_c_scope_13103: {
                                                        'port_c_scope_13104: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize {
                                                                'port_c_scope_13108: {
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
                                        'port_c_scope_12894: {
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
                                            'port_c_scope_12998: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_13002: {
                                                        'port_c_scope_13003: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_13007: {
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
                                        'port_c_scope_12895: {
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
                                            'port_c_scope_12897: {
                                                i1 = 1 as ::core::ffi::c_int;
                                                while i1 <= fsize2 {
                                                    'port_c_scope_12901: {
                                                        'port_c_scope_12902: {
                                                            j1 = 1 as ::core::ffi::c_int;
                                                            while j1 <= fsize2 {
                                                                'port_c_scope_12906: {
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
        'port_c_scope_12105: {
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
            'port_c_scope_12107: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_12111: {
                        let mut numBand: ::core::ffi::c_int =
                            calcBandMax - calcBandMin + 1 as ::core::ffi::c_int;
                        'port_c_scope_12113: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12756: {
                                    'port_c_scope_12757: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12761: {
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
                        'port_c_scope_12114: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= fsize {
                                'port_c_scope_12702: {
                                    'port_c_scope_12703: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12707: {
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
                        'port_c_scope_12117: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12604: {
                                    'port_c_scope_12605: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= fsize {
                                            'port_c_scope_12609: {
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
                        'port_c_scope_12119: {
                            mu1 = 0 as ::core::ffi::c_int;
                            while mu1 < numBand {
                                'port_c_scope_12517: {
                                    'port_c_scope_12518: {
                                        mu2 = 0 as ::core::ffi::c_int;
                                        while mu2 < numBand {
                                            'port_c_scope_12522: {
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
                            'port_c_scope_12122: {
                                'port_c_scope_12123: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12453: {
                                            'port_c_scope_12454: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12458: {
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
                                'port_c_scope_12124: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= fsize {
                                        'port_c_scope_12398: {
                                            'port_c_scope_12399: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12403: {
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
                                'port_c_scope_12126: {
                                    mu1 = 1 as ::core::ffi::c_int;
                                    while mu1 <= numBand {
                                        'port_c_scope_12305: {
                                            'port_c_scope_12306: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= fsize {
                                                    'port_c_scope_12310: {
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
                                'port_c_scope_12127: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12249: {
                                            'port_c_scope_12250: {
                                                mu2 = 0 as ::core::ffi::c_int;
                                                while mu2 < numBand {
                                                    'port_c_scope_12254: {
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
                                'port_c_scope_12130: {
                                    mu1 = 0 as ::core::ffi::c_int;
                                    while mu1 < numBand {
                                        'port_c_scope_12134: {
                                            'port_c_scope_12135: {
                                                mu2 = 0 as ::core::ffi::c_int;
                                                while mu2 < numBand {
                                                    'port_c_scope_12139: {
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
    'port_c_scope_11961: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12070: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    'port_c_scope_11963: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12040: {
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11965: {
        i = 0 as ::core::ffi::c_int;
        while i < fsize3 {
            'port_c_scope_12009: {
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
    'port_c_scope_15632: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16201: {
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
    'port_c_scope_15636: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16150: {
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
    'port_c_scope_15638: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_16111: {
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
    'port_c_scope_15640: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_16050: {
                'port_c_scope_16051: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_16055: {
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
    'port_c_scope_15641: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_15770: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_15773: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_15777: {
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
                            'port_c_scope_15788: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_15792: {
                                        'port_c_scope_15793: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_15797: {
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
    'port_c_scope_15642: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_15699: {
                'port_c_scope_15700: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_15704: {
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
    'port_c_scope_15643: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15663: {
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
    'port_c_scope_13411: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_13982: {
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
    'port_c_scope_13415: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13931: {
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
    'port_c_scope_13417: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13892: {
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
    'port_c_scope_13419: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_13829: {
                'port_c_scope_13830: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_13834: {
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
    'port_c_scope_13420: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_13549: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_13552: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_13556: {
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
                            'port_c_scope_13567: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_13571: {
                                        'port_c_scope_13572: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_13576: {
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
    'port_c_scope_13421: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_13478: {
                'port_c_scope_13479: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_13483: {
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
    'port_c_scope_13422: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_13442: {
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
    'port_c_scope_14073: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15538: {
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
    'port_c_scope_14077: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15487: {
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
    'port_c_scope_14079: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15448: {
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
    'port_c_scope_14081: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15409: {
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
    'port_c_scope_14083: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15370: {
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
    'port_c_scope_14085: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15331: {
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
    'port_c_scope_14087: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_15292: {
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
    'port_c_scope_14089: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_15181: {
                'port_c_scope_15182: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_15186: {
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
    'port_c_scope_14090: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_14525: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_14528: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_14532: {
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
                            'port_c_scope_14543: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_14547: {
                                        'port_c_scope_14548: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_14552: {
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
    'port_c_scope_14091: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_14289: {
                'port_c_scope_14290: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_14294: {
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
    'port_c_scope_14092: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14266: {
                free(*H11r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H11r as *mut ::core::ffi::c_void);
    'port_c_scope_14094: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14236: {
                free(*H11i.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H11i as *mut ::core::ffi::c_void);
    'port_c_scope_14096: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14206: {
                free(*H22r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H22r as *mut ::core::ffi::c_void);
    'port_c_scope_14098: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14176: {
                free(*H22i.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H22i as *mut ::core::ffi::c_void);
    'port_c_scope_14100: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14146: {
                free(*H12r.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H12r as *mut ::core::ffi::c_void);
    'port_c_scope_14102: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14114: {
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
    'port_c_scope_17137: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_19929: {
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
    'port_c_scope_17147: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_19807: {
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
    'port_c_scope_17150: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_18621: {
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
                'port_c_scope_18626: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_19584: {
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
                    'port_c_scope_19491: {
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
                    'port_c_scope_19492: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) || i == n - 1 as ::core::ffi::c_int {
                    'port_c_scope_18631: {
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
                        'port_c_scope_18653: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_19022: {
                                    p1.r = 0.0f64;
                                    p1.i = 0.0f64;
                                    'port_c_scope_19025: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_19095: {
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
                        'port_c_scope_18657: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_18860: {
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
                        'port_c_scope_18658: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_18662: {
                                    tmp1.r = (*u.offset(i1 as isize)).r;
                                    tmp1.i = (*u.offset(i1 as isize)).i;
                                    tmp2.r = (*q.offset(i1 as isize)).r;
                                    tmp2.i = (*q.offset(i1 as isize)).i;
                                    'port_c_scope_18667: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_18671: {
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
    'port_c_scope_17151: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18550: {
                'port_c_scope_18551: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_18555: {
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
        'port_c_scope_18527: {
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
    'port_c_scope_17154: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18466: {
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
        'port_c_scope_18112: {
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
    'port_c_scope_17158: {
        i = 2 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18000: {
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
    'port_c_scope_17159: {
        k = 1 as ::core::ffi::c_int;
        while k <= EVmax {
            'port_c_scope_17603: {
                'port_c_scope_17604: {
                    nn = 1 as ::core::ffi::c_int;
                    while nn <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_17608: {
                            if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                'port_c_scope_17611: {
                                    tmp1.r = 0.0f64;
                                    tmp1.i = 0.0f64;
                                    'port_c_scope_17614: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_17823: {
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
                                    'port_c_scope_17617: {
                                        i = n - nn + 1 as ::core::ffi::c_int;
                                        while i <= n {
                                            'port_c_scope_17621: {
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
        'port_c_scope_17580: {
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
    'port_c_scope_17162: {
        j = 1 as ::core::ffi::c_int;
        while j <= EVmax {
            'port_c_scope_17418: {
                sum = 0.0f64;
                'port_c_scope_17420: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17500: {
                            sum += (*(*ac.offset(j as isize)).offset(i as isize)).r
                                * (*(*ac.offset(j as isize)).offset(i as isize)).r
                                + (*(*ac.offset(j as isize)).offset(i as isize)).i
                                    * (*(*ac.offset(j as isize)).offset(i as isize)).i;
                        }
                        i += 1;
                    }
                }
                sum = 1.0f64 / sqrt(sum);
                'port_c_scope_17422: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17426: {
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
        'port_c_scope_17356: {
            dtime(&raw mut Etime);
            printf(
                b"T5   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Etime - Stime,
            );
        }
    }
    'port_c_scope_17164: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17274: {
                'port_c_scope_17275: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_17279: {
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
    'port_c_scope_17165: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_17249: {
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
    'port_c_scope_18175: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_18277: {
                'port_c_scope_18278: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_18282: {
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
    'port_c_scope_18176: {
        i = N as ::core::ffi::c_int;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_18249: {
                *W.offset(i as isize) = *W.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_18233: {
            printf(
                b"\n error in dstevx_, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                INFO,
            );
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_18212: {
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
    'port_c_scope_20025: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_20220: {
                'port_c_scope_20221: {
                    j = 0 as ::core::ffi::c_int;
                    while j < N {
                        'port_c_scope_20225: {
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
        'port_c_scope_20187: {
            printf(
                b"ERROR in zgetrf_(), info=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    (*Cdet.offset(spin as isize)).r = 1.0f64;
    (*Cdet.offset(spin as isize)).i = 0.0f64;
    'port_c_scope_20030: {
        i = 0 as ::core::ffi::c_int;
        while i < N {
            'port_c_scope_20034: {
                Ctmp = *Cdet.offset(spin as isize);
                if *ipiv.offset(i as isize) != i + 1 as ::core::ffi::c_int {
                    'port_c_scope_20126: {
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
    'port_c_scope_20288: {
        k = 1 as ::core::ffi::c_int;
        while k <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_20292: {
                w = RCdiv(1.0f64, *(*a.offset(k as isize)).offset(k as isize));
                'port_c_scope_20294: {
                    i = k + 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_20298: {
                            *(*a.offset(i as isize)).offset(k as isize) =
                                Cmul(w, *(*a.offset(i as isize)).offset(k as isize));
                            'port_c_scope_20300: {
                                j = k + 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_20304: {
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
    'port_c_scope_9231: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_10999: {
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
    'port_c_scope_9235: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_10948: {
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
    'port_c_scope_9237: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_10908: {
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
    'port_c_scope_9239: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_10847: {
                'port_c_scope_10848: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_10852: {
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
        'port_c_scope_9456: {
            'port_c_scope_10451: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10455: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_10458: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_10462: {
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
                                    'port_c_scope_10476: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_10480: {
                                                'port_c_scope_10481: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_10485: {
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
        'port_c_scope_9459: {
            'port_c_scope_10056: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10060: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_10063: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_10067: {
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
                                    'port_c_scope_10081: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_10085: {
                                                'port_c_scope_10086: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_10090: {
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
        'port_c_scope_9462: {
            'port_c_scope_9770: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_9774: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_9777: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_9781: {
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
                                    'port_c_scope_9792: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_9796: {
                                                'port_c_scope_9797: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_9801: {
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
        'port_c_scope_9465: {
            'port_c_scope_9466: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_9470: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        Anum = *MP.offset(GA_AN as isize);
                        'port_c_scope_9473: {
                            LB_AN = 0 as ::core::ffi::c_int;
                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_9477: {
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
                                    'port_c_scope_9488: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_9492: {
                                                'port_c_scope_9493: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_9497: {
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
        'port_c_scope_9297: {
            'port_c_scope_9371: {
                i = 1 as ::core::ffi::c_int;
                while i <= NUM {
                    'port_c_scope_9375: {
                        'port_c_scope_9376: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= NUM {
                                'port_c_scope_9380: {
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
        'port_c_scope_9298: {
            'port_c_scope_9299: {
                i = 1 as ::core::ffi::c_int;
                while i <= NUM {
                    'port_c_scope_9303: {
                        'port_c_scope_9304: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= NUM {
                                'port_c_scope_9308: {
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
    'port_c_scope_9242: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_9263: {
                free(*T1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*T2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(T1 as *mut ::core::ffi::c_void);
    free(T2 as *mut ::core::ffi::c_void);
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
    'port_c_scope_11044: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11048: {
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
                'port_c_scope_11054: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_11058: {
                            let mut i1: ::core::ffi::c_int = 0;
                            'port_c_scope_11060: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 < tnoA {
                                    'port_c_scope_11064: {
                                        let mut Gh_AN: ::core::ffi::c_int = *(*CGlobals::natn
                                            .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        let mut tnoB: ::core::ffi::c_int =
                                            *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        let mut j1: ::core::ffi::c_int = 0;
                                        'port_c_scope_11068: {
                                            j1 = 0 as ::core::ffi::c_int;
                                            while j1 < tnoB {
                                                'port_c_scope_11072: {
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
                                                    'port_c_scope_11076: {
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
                                                                    'port_c_scope_11318: {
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
                                                                    'port_c_scope_11319: {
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
    'port_c_scope_11702: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_11709: {
                let mut TNO1: ::core::ffi::c_int = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                let fresh3 = &raw mut *r#in.offset(ct_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(
                        (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut *mut *mut dcomplex;
                let mut h_AN: ::core::ffi::c_int = 0;
                'port_c_scope_11713: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_11717: {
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
                            'port_c_scope_11723: {
                                i = 0 as ::core::ffi::c_int;
                                while i < TNO1 {
                                    'port_c_scope_11727: {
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
    use super::{dcomplex, ompi_predefined_communicator_t, ompi_predefined_datatype_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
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
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
