// Original source: source/abc_col-v1.c.
// /*************************************************************************
//   abc_col.c:
//
//   abc_col.c is a program to calculate analytic non-abelian Berry connections
//   and related quanties based on hamiltonian calculated by OpenMX within
//   collinear density functional theory. The hamiltnonian is read from a scfout file.
//
//   Log of abc_col.c:
//
//      21/May/2025  Released by T. Ozaki
//
// **************************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn zgemm_(
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn MPI_Init(
        _: *mut ::core::ffi::c_int,
        _: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn zhegvx_(
        itype: *mut ::core::ffi::c_int,
        jobz: *mut ::core::ffi::c_char,
        range: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        b: *mut dcomplex,
        ldb: *mut ::core::ffi::c_int,
        vl: *mut ::core::ffi::c_double,
        vu: *mut ::core::ffi::c_double,
        il: *mut ::core::ffi::c_int,
        iu: *mut ::core::ffi::c_int,
        abstol: *mut ::core::ffi::c_double,
        m: *mut ::core::ffi::c_int,
        w: *mut ::core::ffi::c_double,
        z__: *mut dcomplex,
        ldz: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        rwork: *mut ::core::ffi::c_double,
        iwork: *mut ::core::ffi::c_int,
        ifail: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn zgetrf_(
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn zgetri_(
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn zheevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut ::core::ffi::c_int,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut ::core::ffi::c_int,
        IU: *mut ::core::ffi::c_int,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut ::core::ffi::c_int,
        W: *mut ::core::ffi::c_double,
        Z: *mut dcomplex,
        LDZ: *mut ::core::ffi::c_int,
        WORK: *mut dcomplex,
        LWORK: *mut ::core::ffi::c_int,
        RWORK: *mut ::core::ffi::c_double,
        IWORK: *mut ::core::ffi::c_int,
        IFAIL: *mut ::core::ffi::c_int,
        INFO: *mut ::core::ffi::c_int,
    );
    fn zgesvd_(
        jobu: *mut ::core::ffi::c_char,
        jobvt: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        s: *mut ::core::ffi::c_double,
        u: *mut dcomplex,
        ldu: *mut ::core::ffi::c_int,
        vt: *mut dcomplex,
        ldvt: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        rwork: *mut ::core::ffi::c_double,
        info: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn dsyevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut ::core::ffi::c_int,
        A: *mut ::core::ffi::c_double,
        LDA: *mut ::core::ffi::c_int,
        VL: *mut ::core::ffi::c_double,
        VU: *mut ::core::ffi::c_double,
        IL: *mut ::core::ffi::c_int,
        IU: *mut ::core::ffi::c_int,
        ABSTOL: *mut ::core::ffi::c_double,
        M: *mut ::core::ffi::c_int,
        W: *mut ::core::ffi::c_double,
        Z: *mut ::core::ffi::c_double,
        LDZ: *mut ::core::ffi::c_int,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut ::core::ffi::c_int,
        IWORK: *mut ::core::ffi::c_int,
        IFAIL: *mut ::core::ffi::c_int,
        INFO: *mut ::core::ffi::c_int,
    );
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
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
pub const print_data: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;
pub const AU2Mucm: ::core::ffi::c_double = 5721.52891433f64;

pub unsafe extern "C" fn Complex(
    mut re: ::core::ffi::c_double,
    mut im: ::core::ffi::c_double,
) -> dcomplex {
    return dcomplex { r: re, i: im };
}
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut spin: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    MPI_Init(&raw mut argc, &raw mut argv);
    CGlobals::Nk1 = 20 as ::core::ffi::c_int;
    CGlobals::Nk2 = 20 as ::core::ffi::c_int;
    CGlobals::Nk3 = 20 as ::core::ffi::c_int;
    read_scfout(argv);
    allocate_free_arrays(
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    Calc_Projection_Functions(CGlobals::PF1, CGlobals::PF2);
    Polarization();
    allocate_free_arrays(
        b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn Dispersion_Berry_Connections() {
    let mut m: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut nkpath: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Nk: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut dk: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut xs: ::core::ffi::c_double = 0.;
    let mut ys: ::core::ffi::c_double = 0.;
    let mut zs: ::core::ffi::c_double = 0.;
    let mut xe: ::core::ffi::c_double = 0.;
    let mut ye: ::core::ffi::c_double = 0.;
    let mut ze: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut dd: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut step: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut kpath_s: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut kpath_e: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut A11: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    nkpath = 4 as ::core::ffi::c_int;
    kpath_s = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nkpath as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14889: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_16139: {
                let fresh8 = &raw mut *kpath_s.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    kpath_e = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nkpath as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_14891: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_16101: {
                let fresh9 = &raw mut *kpath_e.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_14893: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_16029: {
                let fresh10 = &raw mut *A11.offset(m as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_16031: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_16035: {
                            let fresh11 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    spin = 0 as ::core::ffi::c_int;
    dk = 0.005f64;
    *(*kpath_s.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.50f64;
    *(*kpath_s.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.50f64;
    *(*kpath_s.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_s.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_s.offset(3 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_s.offset(3 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_s.offset(3 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_e.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.50f64;
    *(*kpath_e.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_e.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_e.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.50f64;
    *(*kpath_e.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_e.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_e.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_e.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_e.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.25f64;
    *(*kpath_e.offset(3 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_e.offset(3 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.00f64;
    *(*kpath_e.offset(3 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.00f64;
    step = 0.0f64;
    'port_c_scope_14922: {
        p = 0 as ::core::ffi::c_int;
        while p < nkpath {
            'port_c_scope_15059: {
                xs = *(*kpath_s.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                ys = *(*kpath_s.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                zs = *(*kpath_s.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *(*kpath_s.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                xe = *(*kpath_e.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                ye = *(*kpath_e.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                ze = *(*kpath_e.offset(p as isize)).offset(0 as ::core::ffi::c_int as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(1 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *(*kpath_e.offset(p as isize)).offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                dx = xe - xs;
                dy = ye - ys;
                dz = ze - zs;
                d = sqrt(dx * dx + dy * dy + dz * dz);
                Nk = (d / dk) as ::core::ffi::c_int;
                dd = d / Nk as ::core::ffi::c_double;
                'port_c_scope_15072: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop <= Nk {
                        'port_c_scope_15076: {
                            k1 = xs
                                + kloop as ::core::ffi::c_double * dx / Nk as ::core::ffi::c_double;
                            k2 = ys
                                + kloop as ::core::ffi::c_double * dy / Nk as ::core::ffi::c_double;
                            k3 = zs
                                + kloop as ::core::ffi::c_double * dz / Nk as ::core::ffi::c_double;
                            Calc_ABC_A11(spin, k1, k2, k3, CGlobals::PF1, A11, eval);
                            sum0 = 0.0f64;
                            sum1 = 0.0f64;
                            sum2 = 0.0f64;
                            'port_c_scope_15084: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_15113: {
                                        sum0 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum1 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum2 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                            printf(
                                b"%15.12f %15.12f %15.12f %15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                step,
                                sum0,
                                sum1,
                                sum2,
                            );
                            step += dd;
                        }
                        kloop += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_14923: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_15036: {
                free(*kpath_s.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_s as *mut ::core::ffi::c_void);
    'port_c_scope_14925: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_15005: {
                free(*kpath_e.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_e as *mut ::core::ffi::c_void);
    'port_c_scope_14927: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_14947: {
                'port_c_scope_14948: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_14964: {
                            free(*(*A11.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A11.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A11 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Polarization() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut gm: ::core::ffi::c_int = 0;
    let mut lm: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut Pol1: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut Pol2: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut be: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ABC1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ABC2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum00: ::core::ffi::c_double = 0.;
    let mut sum01: ::core::ffi::c_double = 0.;
    let mut sum02: ::core::ffi::c_double = 0.;
    let mut sum10: ::core::ffi::c_double = 0.;
    let mut sum11: ::core::ffi::c_double = 0.;
    let mut sum12: ::core::ffi::c_double = 0.;
    let mut A11: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_16184: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_18280: {
                let fresh12 = &raw mut *A11.offset(m as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_18282: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_18286: {
                            let fresh13 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_16186: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_18222: {
                'port_c_scope_18223: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int {
                        'port_c_scope_18227: {
                            Pol1[spin as usize][i as usize] = 0.0f64;
                            Pol2[spin as usize][i as usize] = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_16187: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17785: {
                'port_c_scope_17786: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_17790: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_ABC_A11(spin, k1, k2, k3, CGlobals::PF1, A11, eval);
                            sum00 = 0.0f64;
                            sum01 = 0.0f64;
                            sum02 = 0.0f64;
                            'port_c_scope_17798: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_18060: {
                                        sum00 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum01 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum02 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                            Pol1[spin as usize][0 as ::core::ffi::c_int as usize] += sum00
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol1[spin as usize][1 as ::core::ffi::c_int as usize] += sum01
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol1[spin as usize][2 as ::core::ffi::c_int as usize] += sum02
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            sum10 = 0.0f64;
                            sum11 = 0.0f64;
                            sum12 = 0.0f64;
                            'port_c_scope_17805: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_17900: {
                                        sum10 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum11 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum12 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                            Pol2[spin as usize][0 as ::core::ffi::c_int as usize] += sum10
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol2[spin as usize][1 as ::core::ffi::c_int as usize] += sum11
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol2[spin as usize][2 as ::core::ffi::c_int as usize] += sum12
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            printf(
                                b"%15.12f %15.12f %15.12f %15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                k1,
                                sum00 + sum10,
                                sum01 + sum11,
                                sum02 + sum12,
                            );
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_16188: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17653: {
                Pol1[spin as usize][0 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol1[spin as usize][1 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol1[spin as usize][2 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_16189: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17294: {
                'port_c_scope_17295: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_17535: {
                            tmp = (Pol2[spin as usize][0 as ::core::ffi::c_int as usize]
                                * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][1 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][2 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            while tmp < 0.0f64 {
                                'port_c_scope_17560: {
                                    tmp += 1.0f64;
                                }
                            }
                            j = tmp as ::core::ffi::c_int;
                            be[i as usize] = tmp - j as ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                Pol1[spin as usize][0 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol1[spin as usize][1 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol1[spin as usize][2 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] *= -AU2Debye;
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_17185: {
            Pol1[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
            Pol1[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            Pol1[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
        }
    }
    let mut AbsD: ::core::ffi::c_double = 0.;
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Edpx: ::core::ffi::c_double = 0.;
    let mut Edpy: ::core::ffi::c_double = 0.;
    let mut Edpz: ::core::ffi::c_double = 0.;
    let mut Cdpx: ::core::ffi::c_double = 0.;
    let mut Cdpy: ::core::ffi::c_double = 0.;
    let mut Cdpz: ::core::ffi::c_double = 0.;
    let mut Bdpx: ::core::ffi::c_double = 0.;
    let mut Bdpy: ::core::ffi::c_double = 0.;
    let mut Bdpz: ::core::ffi::c_double = 0.;
    let mut Tdpx: ::core::ffi::c_double = 0.;
    let mut Tdpy: ::core::ffi::c_double = 0.;
    let mut Tdpz: ::core::ffi::c_double = 0.;
    let mut Edpx_C: ::core::ffi::c_double = 0.;
    let mut Edpy_C: ::core::ffi::c_double = 0.;
    let mut Edpz_C: ::core::ffi::c_double = 0.;
    let mut Cdpx_C: ::core::ffi::c_double = 0.;
    let mut Cdpy_C: ::core::ffi::c_double = 0.;
    let mut Cdpz_C: ::core::ffi::c_double = 0.;
    let mut Bdpx_C: ::core::ffi::c_double = 0.;
    let mut Bdpy_C: ::core::ffi::c_double = 0.;
    let mut Bdpz_C: ::core::ffi::c_double = 0.;
    let mut Tdpx_C: ::core::ffi::c_double = 0.;
    let mut Tdpy_C: ::core::ffi::c_double = 0.;
    let mut Tdpz_C: ::core::ffi::c_double = 0.;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(CellV);
    Edpx = Pol1[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        + Pol2[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        + Pol1[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        + Pol2[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
    Edpy = Pol1[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + Pol2[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + Pol1[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + Pol2[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    Edpz = Pol1[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + Pol2[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + Pol1[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + Pol2[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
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
    Tdpx_C = AU2Mucm * Tdpx / Cell_Volume / AU2Debye;
    Tdpy_C = AU2Mucm * Tdpy / Cell_Volume / AU2Debye;
    Tdpz_C = AU2Mucm * Tdpz / Cell_Volume / AU2Debye;
    Bdpx_C = AU2Mucm * Bdpx / Cell_Volume / AU2Debye;
    Bdpy_C = AU2Mucm * Bdpy / Cell_Volume / AU2Debye;
    Bdpz_C = AU2Mucm * Bdpz / Cell_Volume / AU2Debye;
    Edpx_C = AU2Mucm * Edpx / Cell_Volume / AU2Debye;
    Edpy_C = AU2Mucm * Edpy / Cell_Volume / AU2Debye;
    Edpz_C = AU2Mucm * Edpz / Cell_Volume / AU2Debye;
    Cdpx_C = AU2Mucm * Cdpx / Cell_Volume / AU2Debye;
    Cdpy_C = AU2Mucm * Cdpy / Cell_Volume / AU2Debye;
    Cdpz_C = AU2Mucm * Cdpz / Cell_Volume / AU2Debye;
    printf(
        b"\n*******************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b"                     Cell information                    \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b"*******************************************************\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(b"\n r-space primitive vector (Bohr)\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"  tv1:  %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(
        b"  tv2:  %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(
        b"  tv3:  %10.6f %10.6f %10.6f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(b" k-space primitive vector (Bohr^-1)\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"  rtv1: %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(
        b"  rtv2: %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(
        b"  rtv3: %10.6f %10.6f %10.6f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
        CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
    );
    printf(
        b"  Cell_Volume: %15.10f (Bohr^3)\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        Cell_Volume,
    );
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
        b" Dx     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpx,
        Cdpx,
        Edpx,
        Tdpx,
    );
    fflush(CGlobals::stdout);
    printf(
        b" Dy     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpy,
        Cdpy,
        Edpy,
        Tdpy,
    );
    fflush(CGlobals::stdout);
    printf(
        b" Dz     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpz,
        Cdpz,
        Edpz,
        Tdpz,
    );
    fflush(CGlobals::stdout);
    printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"\n***************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b"              Electric polarization (muC/cm^2) : Berry phase          \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b"***************************************************************\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b"               Background        Core             Electron          Total\n\n\0"
            as *const u8 as *const ::core::ffi::c_char,
    );
    fflush(CGlobals::stdout);
    printf(
        b" Px     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpx_C,
        Cdpx_C,
        Edpx_C,
        Tdpx_C,
    );
    fflush(CGlobals::stdout);
    printf(
        b" Py     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpy_C,
        Cdpy_C,
        Edpy_C,
        Tdpy_C,
    );
    fflush(CGlobals::stdout);
    printf(
        b" Pz     %17.8f %17.8f %17.8f %17.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Bdpz_C,
        Cdpz_C,
        Edpz_C,
        Tdpz_C,
    );
    fflush(CGlobals::stdout);
    printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_16268: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_16288: {
                'port_c_scope_16289: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_16305: {
                            free(*(*A11.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A11.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A11 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn SHG() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut gm: ::core::ffi::c_int = 0;
    let mut lm: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut Pol1: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut Pol2: [[::core::ffi::c_double; 3]; 2] = [[0.; 3]; 2];
    let mut be: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ABC1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ABC2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut A11: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A12: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A21: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A22: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_18360: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_19926: {
                let fresh14 = &raw mut *A11.offset(m as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_19928: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_19932: {
                            let fresh15 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    A12 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_18362: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_19854: {
                let fresh16 = &raw mut *A12.offset(m as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_19856: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_19860: {
                            let fresh17 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t)
                                    .wrapping_mul(CGlobals::Nuomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    A21 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_18364: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_19782: {
                let fresh18 = &raw mut *A21.offset(m as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_19784: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_19788: {
                            let fresh19 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh19 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nomax as size_t)
                                    .wrapping_mul(CGlobals::Nuomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    A22 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_18366: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_19710: {
                let fresh20 = &raw mut *A22.offset(m as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_19712: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_19716: {
                            let fresh21 = &raw mut *(*A22.offset(m as isize)).offset(i as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::Nuomax as size_t)
                                    .wrapping_mul(CGlobals::Nuomax as size_t),
                            ) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_18368: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_19652: {
                'port_c_scope_19653: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int {
                        'port_c_scope_19657: {
                            Pol1[spin as usize][i as usize] = 0.0f64;
                            Pol2[spin as usize][i as usize] = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_18369: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_19218: {
                'port_c_scope_19219: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_19223: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_ABC_Full(
                                spin,
                                k1,
                                k2,
                                k3,
                                CGlobals::PF1,
                                CGlobals::PF2,
                                A11,
                                A12,
                                A21,
                                A22,
                                eval,
                            );
                            sum0 = 0.0f64;
                            sum1 = 0.0f64;
                            sum2 = 0.0f64;
                            'port_c_scope_19231: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_19481: {
                                        sum0 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum1 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum2 += (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                            Pol1[spin as usize][0 as ::core::ffi::c_int as usize] += sum0
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol1[spin as usize][1 as ::core::ffi::c_int as usize] += sum1
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol1[spin as usize][2 as ::core::ffi::c_int as usize] += sum2
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            sum0 = 0.0f64;
                            sum1 = 0.0f64;
                            sum2 = 0.0f64;
                            'port_c_scope_19238: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_19321: {
                                        sum0 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum1 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        sum2 += (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((i * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                            Pol2[spin as usize][0 as ::core::ffi::c_int as usize] += sum0
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol2[spin as usize][1 as ::core::ffi::c_int as usize] += sum1
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            Pol2[spin as usize][2 as ::core::ffi::c_int as usize] += sum2
                                * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                            printf(
                                b"%15.12f %15.12f %15.12f %15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                k1,
                                sum0,
                                sum1,
                                sum2,
                            );
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_18370: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_19086: {
                Pol1[spin as usize][0 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol1[spin as usize][1 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol1[spin as usize][2 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] /=
                    (CGlobals::Nk1 * CGlobals::Nk2 * CGlobals::Nk3) as ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    'port_c_scope_18371: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_18727: {
                'port_c_scope_18728: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_18968: {
                            tmp = (Pol2[spin as usize][0 as ::core::ffi::c_int as usize]
                                * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][1 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][2 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            while tmp < 0.0f64 {
                                'port_c_scope_18993: {
                                    tmp += 1.0f64;
                                }
                            }
                            j = tmp as ::core::ffi::c_int;
                            be[i as usize] = tmp - j as ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] = be
                    [1 as ::core::ffi::c_int as usize]
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + be[2 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + be[3 as ::core::ffi::c_int as usize]
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                Pol1[spin as usize][0 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol1[spin as usize][1 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol1[spin as usize][2 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][0 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][1 as ::core::ffi::c_int as usize] *= -AU2Debye;
                Pol2[spin as usize][2 as ::core::ffi::c_int as usize] *= -AU2Debye;
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_18616: {
            Pol1[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
            Pol1[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            Pol1[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                Pol1[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            Pol2[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                Pol2[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
        }
    }
    'port_c_scope_18373: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_18569: {
                'port_c_scope_18570: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_18585: {
                            free(*(*A11.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A11.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A11 as *mut ::core::ffi::c_void);
    'port_c_scope_18375: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_18513: {
                'port_c_scope_18514: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_18529: {
                            free(*(*A12.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A12.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A12 as *mut ::core::ffi::c_void);
    'port_c_scope_18377: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_18457: {
                'port_c_scope_18458: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_18473: {
                            free(*(*A21.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A21.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A21 as *mut ::core::ffi::c_void);
    'port_c_scope_18379: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_18399: {
                'port_c_scope_18400: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_18416: {
                            free(*(*A22.offset(m as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*A22.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(A22 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_ABC_Full(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut PF1: *mut *mut ::core::ffi::c_double,
    mut PF2: *mut *mut ::core::ffi::c_double,
    mut ABC11: *mut *mut *mut dcomplex,
    mut ABC12: *mut *mut *mut dcomplex,
    mut ABC21: *mut *mut *mut dcomplex,
    mut ABC22: *mut *mut *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut xyz_i: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut lm: ::core::ffi::c_int = 0;
    let mut ln: ::core::ffi::c_int = 0;
    let mut gm: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut del: ::core::ffi::c_double = 1.0e-20f64;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B11: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B12: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B22: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C12: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A12: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    Sk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_8340: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_12576: {
                let fresh4 = &raw mut *dHk.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_8342: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_12535: {
                let fresh5 = &raw mut *dSk.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    A12 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    A21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    B11 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t),
    ) as *mut dcomplex;
    B12 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    B21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    B22 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    C12 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    C21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_8351: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_12176: {
                'port_c_scope_12177: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_12181: {
                            'port_c_scope_12182: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_12294: {
                                        *(*(*ABC11.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_12183: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_12231: {
                                        *(*(*ABC12.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                        *(*(*ABC21.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_12184: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Nuo[spin as usize]
                                    * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_12188: {
                                        *(*(*ABC22.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
    'port_c_scope_8354: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_10315: {
                'port_c_scope_10316: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_10320: {
                            'port_c_scope_10321: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_10325: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_10328: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_10332: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                    tnoB = *CGlobals::Total_NumOrbs
                                                        .offset(GB_AN as isize);
                                                    Bnum = *CGlobals::MP.offset(GB_AN as isize);
                                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    Rx = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize];
                                                    Ry = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize];
                                                    Rz = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize];
                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                        + k2 * l2 as ::core::ffi::c_double
                                                        + k3 * l3 as ::core::ffi::c_double;
                                                    si = sin(2.0f64 * PI * kRn);
                                                    co = cos(2.0f64 * PI * kRn);
                                                    'port_c_scope_10346: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_10350: {
                                                                'port_c_scope_10351: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_10355: {
                                                                            s = *(*(*(*CGlobals::OLP.offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sx = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize) * s;
                                                                            sy = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize) * s;
                                                                            sz = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize) * s;
                                                                            ctmp1.r = (*WF.offset(
                                                                                (m * CGlobals::MatDim
                                                                                    + (Anum + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r * (*WF
                                                                                .offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                            .r + (*WF
                                                                                .offset(
                                                                                    (m * CGlobals::MatDim
                                                                                        + (Anum
                                                                                            + i))
                                                                                        as isize,
                                                                                ))
                                                                            .i
                                                                                * (*WF.offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                                .i;
                                                                            ctmp1.i = (*WF.offset(
                                                                                (m * CGlobals::MatDim
                                                                                    + (Anum + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r * (*WF
                                                                                .offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                            .i - (*WF
                                                                                .offset(
                                                                                    (m * CGlobals::MatDim
                                                                                        + (Anum
                                                                                            + i))
                                                                                        as isize,
                                                                                ))
                                                                            .i
                                                                                * (*WF.offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                                .r;
                                                                            ctmp2.r = ctmp1.r * co
                                                                                - ctmp1.i * si;
                                                                            ctmp2.i = ctmp1.r * si
                                                                                + ctmp1.i * co;
                                                                            if m < CGlobals::No[spin as usize]
                                                                                && n < CGlobals::No
                                                                                    [spin as usize]
                                                                            {
                                                                                'port_c_scope_10366: {
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sz - Rz * s);
                                                                                }
                                                                            } else if m < CGlobals::No
                                                                                [spin as usize]
                                                                                && !(n < CGlobals::No
                                                                                    [spin as usize])
                                                                            {
                                                                                'port_c_scope_10369: {
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*ABC12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sz - Rz * s);
                                                                                }
                                                                            } else if !(m < CGlobals::No
                                                                                [spin as usize])
                                                                                && n < CGlobals::No
                                                                                    [spin as usize]
                                                                            {
                                                                                'port_c_scope_10372: {
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*ABC21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sz - Rz * s);
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_10373: {
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*ABC22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sz - Rz * s);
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
                                                LB_AN += 1;
                                            }
                                        }
                                    }
                                    GA_AN += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
            }
            m += 1;
        }
    }
    Calc_dHk_dSk(dHk, dSk, WF, spin, k1, k2, k3);
    'port_c_scope_8356: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_10156: {
                'port_c_scope_10157: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_10161: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_10163: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_10186: {
                                        csum.r += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).r;
                                        csum.i += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).i;
                                    }
                                    k += 1;
                                }
                            }
                            *B11.offset((j * CGlobals::No[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8357: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_9999: {
                'port_c_scope_10000: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_10004: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_10006: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_10029: {
                                        csum.r += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .r;
                                        csum.i += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .i;
                                    }
                                    k += 1;
                                }
                            }
                            *B12.offset((j * CGlobals::No[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8358: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_9858: {
                'port_c_scope_9859: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_9863: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_9865: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_9888: {
                                        csum.r += *(*PF2.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).r;
                                        csum.i += *(*PF2.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).i;
                                    }
                                    k += 1;
                                }
                            }
                            *B21.offset((j * CGlobals::Nuo[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8359: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_9700: {
                'port_c_scope_9701: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_9705: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_9707: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_9731: {
                                        csum.r += *(*PF2.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .r;
                                        csum.i += *(*PF2.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .i;
                                    }
                                    k += 1;
                                }
                            }
                            *B22.offset((j * CGlobals::Nuo[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Calc_Inverse(CGlobals::No[spin as usize], B11);
    Calc_Inverse(CGlobals::Nuo[spin as usize], B22);
    m = CGlobals::No[spin as usize];
    n = CGlobals::Nuo[spin as usize];
    k = CGlobals::No[spin as usize];
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        B11,
        &raw mut m,
        B12,
        &raw mut k,
        &raw mut beta,
        C12,
        &raw mut m,
    );
    m = CGlobals::Nuo[spin as usize];
    n = CGlobals::No[spin as usize];
    k = CGlobals::Nuo[spin as usize];
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        B22,
        &raw mut m,
        B21,
        &raw mut k,
        &raw mut beta,
        C21,
        &raw mut m,
    );
    'port_c_scope_8370: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_8525: {
                'port_c_scope_8526: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_9353: {
                            ln = CGlobals::No[spin as usize] + n;
                            en = *eval.offset(ln as isize);
                            'port_c_scope_9356: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::No[spin as usize] {
                                    'port_c_scope_9360: {
                                        em = *eval.offset(m as isize);
                                        d = em - en;
                                        tmp1 = d / (d * d + del);
                                        (*A21.offset(
                                            (m * CGlobals::Nuo[spin as usize] + n) as isize,
                                        ))
                                        .r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .r)
                                            * tmp1;
                                        (*A21.offset(
                                            (m * CGlobals::Nuo[spin as usize] + n) as isize,
                                        ))
                                        .i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .i)
                                            * tmp1;
                                    }
                                    m += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                m = CGlobals::No[spin as usize];
                n = CGlobals::No[spin as usize];
                k = CGlobals::Nuo[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    C12,
                    &raw mut m,
                    A21,
                    &raw mut k,
                    &raw mut beta,
                    B11,
                    &raw mut m,
                );
                'port_c_scope_8531: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_9085: {
                            lm = CGlobals::No[spin as usize] + m;
                            em = *eval.offset(lm as isize);
                            'port_c_scope_9088: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::No[spin as usize] {
                                    'port_c_scope_9092: {
                                        en = *eval.offset(n as isize);
                                        d = em - en;
                                        tmp1 = d / (d * d + del);
                                        (*A12.offset(
                                            (m * CGlobals::No[spin as usize] + n) as isize,
                                        ))
                                        .r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((lm * CGlobals::MatDim + n) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((lm * CGlobals::MatDim + n) as isize))
                                            .r)
                                            * tmp1;
                                        (*A12.offset(
                                            (m * CGlobals::No[spin as usize] + n) as isize,
                                        ))
                                        .i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((lm * CGlobals::MatDim + n) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((lm * CGlobals::MatDim + n) as isize))
                                            .i)
                                            * tmp1;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                m = CGlobals::Nuo[spin as usize];
                n = CGlobals::Nuo[spin as usize];
                k = CGlobals::No[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    C21,
                    &raw mut m,
                    A12,
                    &raw mut k,
                    &raw mut beta,
                    B22,
                    &raw mut m,
                );
                'port_c_scope_8536: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_8899: {
                            'port_c_scope_8900: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_8904: {
                                        (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .r = (*B11.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .i;
                                        (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .i = -(*B11.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                'port_c_scope_8537: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_8781: {
                            'port_c_scope_8782: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_8786: {
                                        (*(*(*ABC22.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                                        .r = (*B22.offset(
                                            (j * CGlobals::Nuo[spin as usize] + i) as isize,
                                        ))
                                        .i;
                                        (*(*(*ABC22.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                                        .i = -(*B22.offset(
                                            (j * CGlobals::Nuo[spin as usize] + i) as isize,
                                        ))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                'port_c_scope_8538: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_8663: {
                            'port_c_scope_8664: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_8668: {
                                        (*(*(*ABC12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .r = -(*A12.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .i;
                                        (*(*(*ABC12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .i = (*A12.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                'port_c_scope_8539: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_8543: {
                            'port_c_scope_8544: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_8548: {
                                        (*(*(*ABC21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                                        .r = -(*A21.offset(
                                            (j * CGlobals::Nuo[spin as usize] + i) as isize,
                                        ))
                                        .i;
                                        (*(*(*ABC21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                                        .i = (*A21.offset(
                                            (j * CGlobals::Nuo[spin as usize] + i) as isize,
                                        ))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            xyz_i += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    'port_c_scope_8374: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8482: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_8376: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8452: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
    free(A12 as *mut ::core::ffi::c_void);
    free(A21 as *mut ::core::ffi::c_void);
    free(B11 as *mut ::core::ffi::c_void);
    free(B12 as *mut ::core::ffi::c_void);
    free(B21 as *mut ::core::ffi::c_void);
    free(B22 as *mut ::core::ffi::c_void);
    free(C12 as *mut ::core::ffi::c_void);
    free(C21 as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_ABC_A11(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut PF1: *mut *mut ::core::ffi::c_double,
    mut ABC11: *mut *mut *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut xyz_i: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut lm: ::core::ffi::c_int = 0;
    let mut ln: ::core::ffi::c_int = 0;
    let mut gm: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut del: ::core::ffi::c_double = 1.0e-20f64;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B11: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B12: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C12: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    Sk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12690: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_14787: {
                let fresh6 = &raw mut *dHk.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12692: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_14746: {
                let fresh7 = &raw mut *dSk.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    B11 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t),
    ) as *mut dcomplex;
    B12 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    C12 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    A21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_12697: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_14587: {
                'port_c_scope_14588: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_14592: {
                            'port_c_scope_14593: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_14597: {
                                        *(*(*ABC11.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            m += 1;
        }
    }
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
    'port_c_scope_12700: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::No[spin as usize] {
            'port_c_scope_13632: {
                'port_c_scope_13633: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::No[spin as usize] {
                        'port_c_scope_13637: {
                            'port_c_scope_13638: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_13642: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_13645: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_13649: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                    tnoB = *CGlobals::Total_NumOrbs
                                                        .offset(GB_AN as isize);
                                                    Bnum = *CGlobals::MP.offset(GB_AN as isize);
                                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    Rx = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize];
                                                    Ry = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize];
                                                    Rz = l1 as ::core::ffi::c_double
                                                        * CGlobals::tv
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize]
                                                        + l2 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [2 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                        + l3 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize];
                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                        + k2 * l2 as ::core::ffi::c_double
                                                        + k3 * l3 as ::core::ffi::c_double;
                                                    si = sin(2.0f64 * PI * kRn);
                                                    co = cos(2.0f64 * PI * kRn);
                                                    'port_c_scope_13663: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_13667: {
                                                                'port_c_scope_13668: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_13672: {
                                                                            s = *(*(*(*CGlobals::OLP.offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sx = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize) * s;
                                                                            sy = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize) * s;
                                                                            sz = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize) * s;
                                                                            ctmp1.r = (*WF.offset(
                                                                                (m * CGlobals::MatDim
                                                                                    + (Anum + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r * (*WF
                                                                                .offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                            .r + (*WF
                                                                                .offset(
                                                                                    (m * CGlobals::MatDim
                                                                                        + (Anum
                                                                                            + i))
                                                                                        as isize,
                                                                                ))
                                                                            .i
                                                                                * (*WF.offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                                .i;
                                                                            ctmp1.i = (*WF.offset(
                                                                                (m * CGlobals::MatDim
                                                                                    + (Anum + i))
                                                                                    as isize,
                                                                            ))
                                                                            .r * (*WF
                                                                                .offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                            .i - (*WF
                                                                                .offset(
                                                                                    (m * CGlobals::MatDim
                                                                                        + (Anum
                                                                                            + i))
                                                                                        as isize,
                                                                                ))
                                                                            .i
                                                                                * (*WF.offset(
                                                                                    (n * CGlobals::MatDim
                                                                                        + (Bnum
                                                                                            + j))
                                                                                        as isize,
                                                                                ))
                                                                                .r;
                                                                            ctmp2.r = ctmp1.r * co
                                                                                - ctmp1.i * si;
                                                                            ctmp2.i = ctmp1.r * si
                                                                                + ctmp1.i * co;
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * (sx - Rx * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * (sy - Ry * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * (sz - Rz * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sx - Rx * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sy - Ry * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sz - Rz * s);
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
                        n += 1;
                    }
                }
            }
            m += 1;
        }
    }
    Calc_dHk_dSk(dHk, dSk, WF, spin, k1, k2, k3);
    'port_c_scope_12702: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_13474: {
                'port_c_scope_13475: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_13479: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_13481: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_13504: {
                                        csum.r += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).r;
                                        csum.i += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset((j * CGlobals::MatDim + k) as isize)).i;
                                    }
                                    k += 1;
                                }
                            }
                            *B11.offset((j * CGlobals::No[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_12703: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_13316: {
                'port_c_scope_13317: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_13321: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_13323: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_13347: {
                                        csum.r += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .r;
                                        csum.i += *(*PF1.offset(spin as isize))
                                            .offset((i * CGlobals::MatDim + k) as isize)
                                            * (*WF.offset(
                                                ((j + CGlobals::No[spin as usize])
                                                    * CGlobals::MatDim
                                                    + k)
                                                    as isize,
                                            ))
                                            .i;
                                    }
                                    k += 1;
                                }
                            }
                            *B12.offset((j * CGlobals::No[spin as usize] + i) as isize) = csum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Calc_Inverse_SVD(CGlobals::No[spin as usize], B11);
    m = CGlobals::No[spin as usize];
    n = CGlobals::Nuo[spin as usize];
    k = CGlobals::No[spin as usize];
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        B11,
        &raw mut m,
        B12,
        &raw mut k,
        &raw mut beta,
        C12,
        &raw mut m,
    );
    'port_c_scope_12709: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_12832: {
                'port_c_scope_12833: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_13030: {
                            ln = CGlobals::No[spin as usize] + n;
                            en = *eval.offset(ln as isize);
                            'port_c_scope_13033: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::No[spin as usize] {
                                    'port_c_scope_13037: {
                                        em = *eval.offset(m as isize);
                                        d = em - en;
                                        tmp1 = d / (d * d + del);
                                        (*A21.offset(
                                            (m * CGlobals::Nuo[spin as usize] + n) as isize,
                                        ))
                                        .r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .r)
                                            * tmp1;
                                        (*A21.offset(
                                            (m * CGlobals::Nuo[spin as usize] + n) as isize,
                                        ))
                                        .i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .i)
                                            * tmp1;
                                    }
                                    m += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                m = CGlobals::No[spin as usize];
                n = CGlobals::No[spin as usize];
                k = CGlobals::Nuo[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    C12,
                    &raw mut m,
                    A21,
                    &raw mut k,
                    &raw mut beta,
                    B11,
                    &raw mut m,
                );
                'port_c_scope_12838: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_12842: {
                            'port_c_scope_12843: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_12847: {
                                        (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .r = (*B11.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .i;
                                        (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .i = -(*B11.offset(
                                            (j * CGlobals::No[spin as usize] + i) as isize,
                                        ))
                                        .r;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            xyz_i += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    'port_c_scope_12713: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_12789: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_12715: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_12759: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
    free(A21 as *mut ::core::ffi::c_void);
    free(B11 as *mut ::core::ffi::c_void);
    free(B12 as *mut ::core::ffi::c_void);
    free(C12 as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Inverse(mut n: ::core::ffi::c_int, mut A: *mut dcomplex) {
    let mut info: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    lwork = 8 as ::core::ffi::c_int * n;
    ipiv =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    zgetrf_(&raw mut n, &raw mut n, A, &raw mut n, ipiv, &raw mut info);
    zgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    free(ipiv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Inverse_SVD(mut n: ::core::ffi::c_int, mut A: *mut dcomplex) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut U: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut VT: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    lwork = 5 as ::core::ffi::c_int * n;
    sv = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    U = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    VT = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    rwork = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(lwork as size_t),
    ) as *mut ::core::ffi::c_double;
    zgesvd_(
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        A,
        &raw mut n,
        sv,
        U,
        &raw mut n,
        VT,
        &raw mut n,
        work,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    'port_c_scope_7929: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_8181: {
                printf(
                    b"AAA i=%2d sv=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    *sv.offset(i as isize),
                );
            }
            i += 1;
        }
    }
    'port_c_scope_7930: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_8087: {
                'port_c_scope_8088: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_8092: {
                            (*A.offset((i * n + j) as isize)).r =
                                (*VT.offset((j * n + i) as isize)).r / *sv.offset(i as isize);
                            (*A.offset((i * n + j) as isize)).i =
                                -(*VT.offset((j * n + i) as isize)).i / *sv.offset(i as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    M = n;
    N = n;
    K = n;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut M,
        &raw mut N,
        &raw mut K,
        &raw mut alpha,
        A,
        &raw mut M,
        U,
        &raw mut K,
        &raw mut beta,
        VT,
        &raw mut M,
    );
    'port_c_scope_7935: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_7979: {
                'port_c_scope_7980: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_7984: {
                            *A.offset((i * n + j) as isize) = *VT.offset((i * n + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(sv as *mut ::core::ffi::c_void);
    free(U as *mut ::core::ffi::c_void);
    free(VT as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Projection_Functions(
    mut PF1: *mut *mut ::core::ffi::c_double,
    mut PF2: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut p3: ::core::ffi::c_int = 0;
    let mut k_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut DM1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DM2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    DM1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    DM2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    Sk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    k_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Nk1 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_6399: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_7661: {
                let fresh2 = &raw mut *k_op.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::Nk2 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_7663: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_7667: {
                            let fresh3 = &raw mut *(*k_op.offset(i as isize)).offset(j as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(CGlobals::Nk3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_6400: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_7606: {
                'port_c_scope_7607: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_7611: {
                            'port_c_scope_7612: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_7616: {
                                        *(*(*k_op.offset(i as isize)).offset(j as isize))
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
    'port_c_scope_6401: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_7370: {
                'port_c_scope_7371: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_7375: {
                            'port_c_scope_7376: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_7380: {
                                        if *(*(*k_op.offset(i as isize)).offset(j as isize))
                                            .offset(k as isize)
                                            == -(999 as ::core::ffi::c_int)
                                        {
                                            'port_c_scope_7383: {
                                                if i == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * i == CGlobals::Nk1
                                                {
                                                    'port_c_scope_7537: {
                                                        ii = i;
                                                    }
                                                } else {
                                                    'port_c_scope_7538: {
                                                        ii = CGlobals::Nk1 - i;
                                                    }
                                                }
                                                if j == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * j == CGlobals::Nk2
                                                {
                                                    'port_c_scope_7510: {
                                                        ij = j;
                                                    }
                                                } else {
                                                    'port_c_scope_7511: {
                                                        ij = CGlobals::Nk2 - j;
                                                    }
                                                }
                                                if k == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * k == CGlobals::Nk3
                                                {
                                                    'port_c_scope_7483: {
                                                        ik = k;
                                                    }
                                                } else {
                                                    'port_c_scope_7484: {
                                                        ik = CGlobals::Nk3 - k;
                                                    }
                                                }
                                                if (i == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * i == CGlobals::Nk1)
                                                    && (j == 0 as ::core::ffi::c_int
                                                        || 2 as ::core::ffi::c_int * j
                                                            == CGlobals::Nk2)
                                                    && (k == 0 as ::core::ffi::c_int
                                                        || 2 as ::core::ffi::c_int * k
                                                            == CGlobals::Nk3)
                                                {
                                                    'port_c_scope_7389: {
                                                        *(*(*k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_7390: {
                                                        *(*(*k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            2 as ::core::ffi::c_int;
                                                        *(*(*k_op.offset(ii as isize))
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
    CGlobals::T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_6403: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_7308: {
                'port_c_scope_7309: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_7313: {
                            'port_c_scope_7314: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_7318: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                        {
                                            'port_c_scope_7321: {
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
    CGlobals::TK2i = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::TK2j = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::TK2k = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::T_knum as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::T_knum = 0 as ::core::ffi::c_int;
    'port_c_scope_6412: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_7057: {
                k1 = i as ::core::ffi::c_double / CGlobals::Nk1 as ::core::ffi::c_double;
                'port_c_scope_7059: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_7063: {
                            k2 =
                                j as ::core::ffi::c_double / CGlobals::Nk2 as ::core::ffi::c_double;
                            'port_c_scope_7065: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_7069: {
                                        k3 = k as ::core::ffi::c_double
                                            / CGlobals::Nk3 as ::core::ffi::c_double;
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*k_op.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                        {
                                            'port_c_scope_7073: {
                                                *CGlobals::T_KGrids1
                                                    .offset(CGlobals::T_knum as isize) = k1;
                                                *CGlobals::T_KGrids2
                                                    .offset(CGlobals::T_knum as isize) = k2;
                                                *CGlobals::T_KGrids3
                                                    .offset(CGlobals::T_knum as isize) = k3;
                                                *CGlobals::T_k_op
                                                    .offset(CGlobals::T_knum as isize) =
                                                    *(*(*k_op.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize);
                                                *CGlobals::TK2i.offset(CGlobals::T_knum as isize) =
                                                    i;
                                                *CGlobals::TK2j.offset(CGlobals::T_knum as isize) =
                                                    j;
                                                *CGlobals::TK2k.offset(CGlobals::T_knum as isize) =
                                                    k;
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
    CGlobals::tweight = 0.0f64;
    'port_c_scope_6414: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < CGlobals::T_knum {
            'port_c_scope_7032: {
                CGlobals::tweight +=
                    *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
            }
            kloop += 1;
        }
    }
    'port_c_scope_6415: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_6530: {
                'port_c_scope_6531: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_6990: {
                            *DM1.offset(i as isize) = 0.0f64;
                            *DM2.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_6532: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_6634: {
                            p1 = *CGlobals::TK2i.offset(kloop as isize);
                            p2 = *CGlobals::TK2j.offset(kloop as isize);
                            p3 = *CGlobals::TK2k.offset(kloop as isize);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            'port_c_scope_6643: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_6775: {
                                        'port_c_scope_6776: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_6780: {
                                                    'port_c_scope_6781: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_6785: {
                                                                tmp = (*WF.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r * (*WF.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .r + (*WF.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i * (*WF.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                                *DM1.offset(
                                                                    (i * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ) -= *CGlobals::T_k_op
                                                                    .offset(kloop as isize)
                                                                    as ::core::ffi::c_double
                                                                    * tmp;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                            'port_c_scope_6644: {
                                mu = CGlobals::No[spin as usize];
                                while mu < CGlobals::MatDim {
                                    'port_c_scope_6648: {
                                        'port_c_scope_6649: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_6653: {
                                                    'port_c_scope_6654: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_6658: {
                                                                tmp = (*WF.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r * (*WF.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .r + (*WF.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i * (*WF.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                                *DM2.offset(
                                                                    (i * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ) -= *CGlobals::T_k_op
                                                                    .offset(kloop as isize)
                                                                    as ::core::ffi::c_double
                                                                    * tmp;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                'port_c_scope_6533: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_6610: {
                            *DM1.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_6534: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_6586: {
                            *DM2.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                lapack_dsyevx(
                    CGlobals::MatDim,
                    1 as ::core::ffi::c_int,
                    CGlobals::No[spin as usize],
                    DM1,
                    *PF1.offset(spin as isize),
                    eval,
                );
                lapack_dsyevx(
                    CGlobals::MatDim,
                    1 as ::core::ffi::c_int,
                    CGlobals::Nuo[spin as usize],
                    DM2,
                    *PF2.offset(spin as isize),
                    eval,
                );
            }
            spin += 1;
        }
    }
    free(DM1 as *mut ::core::ffi::c_void);
    free(DM2 as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_6422: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_6435: {
                'port_c_scope_6436: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_6452: {
                            free(*(*k_op.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*k_op.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(k_op as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Hk_Sk(
    mut Hk: *mut dcomplex,
    mut Sk: *mut dcomplex,
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h: ::core::ffi::c_double = 0.;
    'port_c_scope_4868: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_5242: {
                *Hk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Sk.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_4869: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_4873: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_4876: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_4880: {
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
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            'port_c_scope_4891: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_4895: {
                                        'port_c_scope_4896: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_4900: {
                                                    h = *(*(*(*(*CGlobals::Hks
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += h * co;
                                                    (*Hk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += h * si;
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += s * co;
                                                    (*Sk.offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += s * si;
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
    };
}
pub unsafe extern "C" fn Calc_dHk_dSk(
    mut dHk: *mut *mut dcomplex,
    mut dSk: *mut *mut dcomplex,
    mut WF: *mut dcomplex,
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut Rx: ::core::ffi::c_double = 0.;
    let mut Ry: ::core::ffi::c_double = 0.;
    let mut Rz: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h: ::core::ffi::c_double = 0.;
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    work = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    'port_c_scope_5299: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_6260: {
                *(*dHk.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dHk.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dHk.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dSk.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dSk.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dSk.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_5300: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_5480: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_5483: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_5487: {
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
                            Rx = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize];
                            Ry = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize];
                            Rz = l1 as ::core::ffi::c_double
                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                + l2 as ::core::ffi::c_double
                                    * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                + l3 as ::core::ffi::c_double
                                    * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize];
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            'port_c_scope_5501: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_5505: {
                                        'port_c_scope_5506: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_5510: {
                                                    h = *(*(*(*(*CGlobals::Hks
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*dHk.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * h * Rx;
                                                    (*(*dHk.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * h * Rx;
                                                    (*(*dHk.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * h * Ry;
                                                    (*(*dHk.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * h * Ry;
                                                    (*(*dHk.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * h * Rz;
                                                    (*(*dHk.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * h * Rz;
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    (*(*dSk.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * s * Rx;
                                                    (*(*dSk.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * s * Rx;
                                                    (*(*dSk.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * s * Ry;
                                                    (*(*dSk.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * s * Ry;
                                                    (*(*dSk.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .r += -si * s * Rz;
                                                    (*(*dSk.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(
                                                        ((Bnum + j) * CGlobals::MatDim + Anum + i)
                                                            as isize,
                                                    ))
                                                    .i += co * s * Rz;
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
    'port_c_scope_5301: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_5313: {
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut alpha,
                    *dHk.offset(i as isize),
                    &raw mut CGlobals::MatDim,
                    WF,
                    &raw mut CGlobals::MatDim,
                    &raw mut beta,
                    work,
                    &raw mut CGlobals::MatDim,
                );
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut alpha,
                    WF,
                    &raw mut CGlobals::MatDim,
                    work,
                    &raw mut CGlobals::MatDim,
                    &raw mut beta,
                    *dHk.offset(i as isize),
                    &raw mut CGlobals::MatDim,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut alpha,
                    *dSk.offset(i as isize),
                    &raw mut CGlobals::MatDim,
                    WF,
                    &raw mut CGlobals::MatDim,
                    &raw mut beta,
                    work,
                    &raw mut CGlobals::MatDim,
                );
                zgemm_(
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut CGlobals::MatDim,
                    &raw mut alpha,
                    WF,
                    &raw mut CGlobals::MatDim,
                    work,
                    &raw mut CGlobals::MatDim,
                    &raw mut beta,
                    *dSk.offset(i as isize),
                    &raw mut CGlobals::MatDim,
                );
            }
            i += 1;
        }
    }
    free(work as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn lapack_zhegvx(
    mut N: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut B: *mut dcomplex,
    mut Z: *mut dcomplex,
    mut W: *mut ::core::ffi::c_double,
) {
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut ITYPE: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDB: ::core::ffi::c_int = 0;
    let mut LDZ: ::core::ffi::c_int = 0;
    let mut IL: ::core::ffi::c_int = 0;
    let mut IU: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut M: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    ITYPE = 1 as ::core::ffi::c_int;
    LDA = N;
    LDB = N;
    LDZ = N;
    IL = 1 as ::core::ffi::c_int;
    IU = N;
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(7 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(5 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_int;
    IFAIL =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(N as size_t))
            as *mut ::core::ffi::c_int;
    zhegvx_(
        &raw mut ITYPE,
        JOBZ,
        RANGE,
        UPLO,
        &raw mut N,
        A,
        &raw mut LDA,
        B,
        &raw mut LDB,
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
        &raw mut LWORK,
        RWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn lapack_zheevx(
    mut N: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut WF: *mut dcomplex,
    mut W: *mut ::core::ffi::c_double,
) {
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut i: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDZ: ::core::ffi::c_int = 0;
    let mut IL: ::core::ffi::c_int = 0;
    let mut IU: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut M: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Z: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    LDA = N;
    LDZ = N;
    IL = 1 as ::core::ffi::c_int;
    IU = N;
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(7 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(5 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_int;
    IFAIL =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(N as size_t))
            as *mut ::core::ffi::c_int;
    Z = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul((N * N) as size_t))
        as *mut dcomplex;
    zheevx_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut N,
        A,
        &raw mut LDA,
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
        &raw mut LWORK,
        RWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    'port_c_scope_4247: {
        i = 0 as ::core::ffi::c_int;
        while i < N * N {
            *WF.offset(i as isize) = *Z.offset(i as isize);
            i += 1;
        }
    }
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn lapack_dsyevx(
    mut N: ::core::ffi::c_int,
    mut IL: ::core::ffi::c_int,
    mut IU: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
    mut WF: *mut ::core::ffi::c_double,
    mut W: *mut ::core::ffi::c_double,
) {
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut i: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDZ: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut M: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    LDA = N;
    LDZ = N;
    LWORK = 8 as ::core::ffi::c_int * N;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(5 as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_int;
    IFAIL =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(N as size_t))
            as *mut ::core::ffi::c_int;
    dsyevx_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut N,
        A,
        &raw mut LDA,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        W,
        WF,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    free(WORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn allocate_free_arrays(mut mode: *mut ::core::ffi::c_char) {
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    if strcasecmp(
        mode,
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_3566: {
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MatDim = 0 as ::core::ffi::c_int;
            'port_c_scope_3703: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_4002: {
                        *CGlobals::MP.offset(GA_AN as isize) = CGlobals::MatDim;
                        CGlobals::MatDim += *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                    }
                    GA_AN += 1;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_3871: {
                    CGlobals::No[0 as ::core::ffi::c_int as usize] =
                        CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                    CGlobals::No[1 as ::core::ffi::c_int as usize] =
                        CGlobals::Valence_Electrons / 2 as ::core::ffi::c_int;
                    CGlobals::Nuo[0 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[0 as ::core::ffi::c_int as usize];
                    CGlobals::Nuo[1 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_3872: {
                    CGlobals::No[0 as ::core::ffi::c_int as usize] = (CGlobals::Valence_Electrons
                        + 2 as ::core::ffi::c_int
                            * floor(CGlobals::Total_SpinS + 1.0e-4f64) as ::core::ffi::c_int)
                        / 2 as ::core::ffi::c_int;
                    CGlobals::No[1 as ::core::ffi::c_int as usize] = (CGlobals::Valence_Electrons
                        - 2 as ::core::ffi::c_int
                            * floor(CGlobals::Total_SpinS + 1.0e-4f64) as ::core::ffi::c_int)
                        / 2 as ::core::ffi::c_int;
                    CGlobals::Nuo[0 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[0 as ::core::ffi::c_int as usize];
                    CGlobals::Nuo[1 as ::core::ffi::c_int as usize] =
                        CGlobals::MatDim - CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            }
            if CGlobals::No[0 as ::core::ffi::c_int as usize]
                < CGlobals::No[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_3842: {
                    CGlobals::Nomax = CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_3843: {
                    CGlobals::Nomax = CGlobals::No[0 as ::core::ffi::c_int as usize];
                }
            }
            if CGlobals::Nuo[0 as ::core::ffi::c_int as usize]
                < CGlobals::Nuo[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_3813: {
                    CGlobals::Nuomax = CGlobals::Nuo[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_3814: {
                    CGlobals::Nuomax = CGlobals::Nuo[0 as ::core::ffi::c_int as usize];
                }
            }
            CGlobals::PF1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3708: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_3765: {
                        let fresh0 = &raw mut *CGlobals::PF1.offset(spin as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::No[spin as usize] as size_t)
                                .wrapping_mul(CGlobals::MatDim as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            CGlobals::PF2 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3710: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_3714: {
                        let fresh1 = &raw mut *CGlobals::PF2.offset(spin as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t)
                                .wrapping_mul(CGlobals::MatDim as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
        }
    } else if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_3569: {
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            'port_c_scope_3571: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_3664: {
                        free(*CGlobals::PF1.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::PF1 as *mut ::core::ffi::c_void);
            'port_c_scope_3573: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_3634: {
                        free(*CGlobals::PF2.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::PF2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::T_k_op as *mut ::core::ffi::c_void);
            free(CGlobals::TK2i as *mut ::core::ffi::c_void);
            free(CGlobals::TK2j as *mut ::core::ffi::c_void);
            free(CGlobals::TK2k as *mut ::core::ffi::c_void);
        }
    }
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

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    pub static mut Nk2: ::core::ffi::c_int = 0;
    pub static mut Nk3: ::core::ffi::c_int = 0;
    pub static mut T_knum: ::core::ffi::c_int = 0;
    pub static mut MatDim: ::core::ffi::c_int = 0;
    pub static mut Nk1: ::core::ffi::c_int = 0;
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut No: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut Nuo: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut Nomax: ::core::ffi::c_int = 0;
    pub static mut Nuomax: ::core::ffi::c_int = 0;
    pub static mut TK2i: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut TK2j: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut TK2k: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut T_k_op: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut tweight: ::core::ffi::c_double = 0.;
    pub static mut T_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut PF1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut PF2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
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
