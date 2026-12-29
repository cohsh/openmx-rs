// Original source: source/abc_col-v4.c.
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
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn dsygvx_(
        itype: *mut ::core::ffi::c_int,
        jobz: *mut ::core::ffi::c_char,
        range: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut ::core::ffi::c_int,
        a: *mut ::core::ffi::c_double,
        lda: *mut ::core::ffi::c_int,
        b: *mut ::core::ffi::c_double,
        ldb: *mut ::core::ffi::c_int,
        vl: *mut ::core::ffi::c_double,
        vu: *mut ::core::ffi::c_double,
        il: *mut ::core::ffi::c_int,
        iu: *mut ::core::ffi::c_int,
        abstol: *mut ::core::ffi::c_double,
        m: *mut ::core::ffi::c_int,
        w: *mut ::core::ffi::c_double,
        z: *mut ::core::ffi::c_double,
        ldz: *mut ::core::ffi::c_int,
        work: *mut ::core::ffi::c_double,
        lwork: *mut ::core::ffi::c_int,
        iwork: *mut ::core::ffi::c_int,
        ifail: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const conductivity_unit: ::core::ffi::c_double = 4599847.9907856912f64;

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
    MPI_Init(&raw mut argc, &raw mut argv);
    CGlobals::job_id = 7 as ::core::ffi::c_int;
    CGlobals::Nk1 = 9 as ::core::ffi::c_int;
    CGlobals::Nk2 = 9 as ::core::ffi::c_int;
    CGlobals::Nk3 = 9 as ::core::ffi::c_int;
    read_scfout(argv);
    allocate_free_arrays(
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    Set_Kpoints();
    if CGlobals::job_id == 1 as ::core::ffi::c_int {
        Chern_Number();
    } else if CGlobals::job_id == 2 as ::core::ffi::c_int {
        Dispersion_Berry_Connections();
    } else if !(CGlobals::job_id == 3 as ::core::ffi::c_int) {
        if CGlobals::job_id == 4 as ::core::ffi::c_int {
            Polarization();
        } else if CGlobals::job_id == 5 as ::core::ffi::c_int {
            Linear_Opt_Conductivity();
        } else if CGlobals::job_id == 6 as ::core::ffi::c_int {
            Linear_Opt_Conductivity_Berry_Connection();
        } else if CGlobals::job_id == 7 as ::core::ffi::c_int {
            SHG();
        }
    }
    allocate_free_arrays(
        b"free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn SHG() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Ng: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut omega_min: ::core::ffi::c_double = 0.;
    let mut omega_max: ::core::ffi::c_double = 0.;
    let mut domega: ::core::ffi::c_double = 0.;
    let mut eta: ::core::ffi::c_double = 0.;
    let mut scissor: ::core::ffi::c_double = 0.;
    let mut fl: ::core::ffi::c_double = 0.;
    let mut r#fn: ::core::ffi::c_double = 0.;
    let mut fm: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut el: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut Beta: ::core::ffi::c_double = 0.;
    let mut wmn: ::core::ffi::c_double = 0.;
    let mut wml: ::core::ffi::c_double = 0.;
    let mut wln: ::core::ffi::c_double = 0.;
    let mut fln: ::core::ffi::c_double = 0.;
    let mut fnm: ::core::ffi::c_double = 0.;
    let mut fml: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut omega_gg: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut w1: ::core::ffi::c_double = 0.;
    let mut w2: ::core::ffi::c_double = 0.;
    let mut w3: ::core::ffi::c_double = 0.;
    let mut w4: ::core::ffi::c_double = 0.;
    let mut Dmnb: ::core::ffi::c_double = 0.;
    let mut Dmnc: ::core::ffi::c_double = 0.;
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut rnm: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut rml: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut rln: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut rmn: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut rnm_gg: [[dcomplex; 3]; 3] = [[dcomplex { r: 0., i: 0. }; 3]; 3];
    let mut rmn_gg: [[dcomplex; 3]; 3] = [[dcomplex { r: 0., i: 0. }; 3]; 3];
    let mut term1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut term2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut term3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut term4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Afull: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut A11: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A12: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A21: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A22: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut chi0: [[[dcomplex; 3]; 3]; 3] = [[[dcomplex { r: 0., i: 0. }; 3]; 3]; 3];
    let mut chi_e: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    let mut chi_i: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut dcomplex>();
    Ng = 10 as ::core::ffi::c_int;
    omega_min = 0.0f64;
    omega_max = 7.0f64 / eV2Hartree;
    domega = (omega_max - omega_min) / (Ng - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    eta = 0.00f64 / eV2Hartree;
    Beta = 10000.0f64;
    scissor = 1.151f64 / eV2Hartree;
    Afull = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_34233: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_38478: {
                let fresh37 = &raw mut *Afull.offset(i as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::MatDim as size_t)
                        .wrapping_mul(CGlobals::MatDim as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_34235: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_38406: {
                let fresh38 = &raw mut *A11.offset(m as isize);
                *fresh38 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_38408: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_38412: {
                            let fresh39 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh39 = malloc(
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
    'port_c_scope_34237: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_38334: {
                let fresh40 = &raw mut *A12.offset(m as isize);
                *fresh40 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_38336: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_38340: {
                            let fresh41 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh41 = malloc(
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
    'port_c_scope_34239: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_38262: {
                let fresh42 = &raw mut *A21.offset(m as isize);
                *fresh42 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_38264: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_38268: {
                            let fresh43 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh43 = malloc(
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
    'port_c_scope_34241: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_38190: {
                let fresh44 = &raw mut *A22.offset(m as isize);
                *fresh44 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_38192: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_38196: {
                            let fresh45 = &raw mut *(*A22.offset(m as isize)).offset(i as isize);
                            *fresh45 = malloc(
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
    omega_gg = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_34247: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_38097: {
                let fresh46 = &raw mut *omega_gg.offset(i as isize);
                *fresh46 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::MatDim as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_34249: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_38056: {
                let fresh47 = &raw mut *dHk.offset(i as isize);
                *fresh47 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_34251: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_38015: {
                let fresh48 = &raw mut *dSk.offset(i as isize);
                *fresh48 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    chi_e = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_34253: {
        a = 0 as ::core::ffi::c_int;
        while a < 3 as ::core::ffi::c_int {
            'port_c_scope_37875: {
                let fresh49 = &raw mut *chi_e.offset(a as isize);
                *fresh49 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_37877: {
                    b = 0 as ::core::ffi::c_int;
                    while b < 3 as ::core::ffi::c_int {
                        'port_c_scope_37881: {
                            let fresh50 = &raw mut *(*chi_e.offset(a as isize)).offset(b as isize);
                            *fresh50 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_37883: {
                                c = 0 as ::core::ffi::c_int;
                                while c < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37887: {
                                        let fresh51 = &raw mut *(*(*chi_e.offset(a as isize))
                                            .offset(b as isize))
                                        .offset(c as isize);
                                        *fresh51 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(Ng as size_t),
                                        )
                                            as *mut dcomplex;
                                        'port_c_scope_37889: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < Ng {
                                                'port_c_scope_37893: {
                                                    *(*(*(*chi_e.offset(a as isize))
                                                        .offset(b as isize))
                                                    .offset(c as isize))
                                                    .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    c += 1;
                                }
                            }
                        }
                        b += 1;
                    }
                }
            }
            a += 1;
        }
    }
    chi_i = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_34255: {
        a = 0 as ::core::ffi::c_int;
        while a < 3 as ::core::ffi::c_int {
            'port_c_scope_37735: {
                let fresh52 = &raw mut *chi_i.offset(a as isize);
                *fresh52 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_37737: {
                    b = 0 as ::core::ffi::c_int;
                    while b < 3 as ::core::ffi::c_int {
                        'port_c_scope_37741: {
                            let fresh53 = &raw mut *(*chi_i.offset(a as isize)).offset(b as isize);
                            *fresh53 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_37743: {
                                c = 0 as ::core::ffi::c_int;
                                while c < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37747: {
                                        let fresh54 = &raw mut *(*(*chi_i.offset(a as isize))
                                            .offset(b as isize))
                                        .offset(c as isize);
                                        *fresh54 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(Ng as size_t),
                                        )
                                            as *mut dcomplex;
                                        'port_c_scope_37749: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < Ng {
                                                'port_c_scope_37753: {
                                                    *(*(*(*chi_i.offset(a as isize))
                                                        .offset(b as isize))
                                                    .offset(c as isize))
                                                    .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    c += 1;
                                }
                            }
                        }
                        b += 1;
                    }
                }
            }
            a += 1;
        }
    }
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    ));
    Calc_Guiding_Functions_1_2(CGlobals::PF1, CGlobals::PF2);
    Calc_FR_1_2(CGlobals::PF1, CGlobals::PF2);
    'port_c_scope_34260: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_34979: {
                'port_c_scope_34980: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_35134: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            'port_c_scope_35140: {
                                i = CGlobals::No[spin as usize];
                                while i < CGlobals::MatDim {
                                    'port_c_scope_37594: {
                                        *eval.offset(i as isize) += scissor;
                                    }
                                    i += 1;
                                }
                            }
                            Calc_A11_A12_A21_A22(
                                spin,
                                k1,
                                k2,
                                k3,
                                WF,
                                eval,
                                CGlobals::PF1,
                                CGlobals::PF2,
                                A11,
                                A12,
                                A21,
                                A22,
                            );
                            'port_c_scope_35142: {
                                p = 0 as ::core::ffi::c_int;
                                while p < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37455: {
                                        'port_c_scope_37456: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::No[spin as usize] {
                                                'port_c_scope_37460: {
                                                    'port_c_scope_37461: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_37465: {
                                                                *(*Afull.offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::MatDim + i)
                                                                            as isize,
                                                                    ) = Cadd(
                                                                    *(*(*A11.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::No
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
                                                                    ),
                                                                    *(*(*A11.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::No
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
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
                                    p += 1;
                                }
                            }
                            'port_c_scope_35143: {
                                p = 0 as ::core::ffi::c_int;
                                while p < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37336: {
                                        'port_c_scope_37337: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::No[spin as usize] {
                                                'port_c_scope_37341: {
                                                    'port_c_scope_37342: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_37346: {
                                                                *(*Afull.offset(p as isize))
                                                                    .offset(
                                                                        ((j + CGlobals::No
                                                                            [spin as usize])
                                                                            * CGlobals::MatDim
                                                                            + i)
                                                                            as isize,
                                                                    ) = Cadd(
                                                                    *(*(*A12.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::No
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
                                                                    ),
                                                                    *(*(*A12.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::No
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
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
                                    p += 1;
                                }
                            }
                            'port_c_scope_35144: {
                                p = 0 as ::core::ffi::c_int;
                                while p < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37218: {
                                        'port_c_scope_37219: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::Nuo[spin as usize] {
                                                'port_c_scope_37223: {
                                                    'port_c_scope_37224: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_37228: {
                                                                *(*Afull.offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::MatDim
                                                                            + i
                                                                            + CGlobals::No
                                                                                [spin as usize])
                                                                            as isize,
                                                                    ) = Cadd(
                                                                    *(*(*A21.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::Nuo
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
                                                                    ),
                                                                    *(*(*A21.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::Nuo
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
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
                                    p += 1;
                                }
                            }
                            'port_c_scope_35145: {
                                p = 0 as ::core::ffi::c_int;
                                while p < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37091: {
                                        'port_c_scope_37092: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::Nuo[spin as usize] {
                                                'port_c_scope_37096: {
                                                    'port_c_scope_37097: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_37101: {
                                                                *(*Afull.offset(p as isize))
                                                                    .offset(
                                                                        ((j + CGlobals::No
                                                                            [spin as usize])
                                                                            * CGlobals::MatDim
                                                                            + i
                                                                            + CGlobals::No
                                                                                [spin as usize])
                                                                            as isize,
                                                                    ) = Cadd(
                                                                    *(*(*A22.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::Nuo
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
                                                                    ),
                                                                    *(*(*A22.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(p as isize))
                                                                    .offset(
                                                                        (j * CGlobals::Nuo
                                                                            [spin as usize]
                                                                            + i)
                                                                            as isize,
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
                                    p += 1;
                                }
                            }
                            'port_c_scope_35146: {
                                p = 0 as ::core::ffi::c_int;
                                while p < 3 as ::core::ffi::c_int {
                                    'port_c_scope_37045: {
                                        'port_c_scope_37046: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_37050: {
                                                    *(*Afull.offset(p as isize)).offset(
                                                        (i * CGlobals::MatDim + i) as isize,
                                                    ) = Complex(0.0f64, 0.0f64);
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            Calc_dHk_dSk(dHk, dSk, WF, spin, k1, k2, k3);
                            'port_c_scope_35148: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::MatDim {
                                    'port_c_scope_36862: {
                                        *(*omega_gg.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(n as isize) = (*(*dHk
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset((n * CGlobals::MatDim + n) as isize))
                                        .r - *eval.offset(n as isize)
                                            * (*(*dSk.offset(0 as ::core::ffi::c_int as isize))
                                                .offset((n * CGlobals::MatDim + n) as isize))
                                            .r;
                                        *(*omega_gg.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(n as isize) = (*(*dHk
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset((n * CGlobals::MatDim + n) as isize))
                                        .r - *eval.offset(n as isize)
                                            * (*(*dSk.offset(1 as ::core::ffi::c_int as isize))
                                                .offset((n * CGlobals::MatDim + n) as isize))
                                            .r;
                                        *(*omega_gg.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(n as isize) = (*(*dHk
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset((n * CGlobals::MatDim + n) as isize))
                                        .r - *eval.offset(n as isize)
                                            * (*(*dSk.offset(2 as ::core::ffi::c_int as isize))
                                                .offset((n * CGlobals::MatDim + n) as isize))
                                            .r;
                                    }
                                    n += 1;
                                }
                            }
                            'port_c_scope_35149: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_36145: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_36147: {
                                            a = 0 as ::core::ffi::c_int;
                                            while a < 3 as ::core::ffi::c_int {
                                                'port_c_scope_36788: {
                                                    'port_c_scope_36789: {
                                                        b = 0 as ::core::ffi::c_int;
                                                        while b < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_36793: {
                                                                'port_c_scope_36794: {
                                                                    c = 0 as ::core::ffi::c_int;
                                                                    while c < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_36798: {
                                                                            chi0[a as usize]
                                                                                [b as usize]
                                                                                [c as usize] =
                                                                                Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                        }
                                                                        c += 1;
                                                                    }
                                                                }
                                                            }
                                                            b += 1;
                                                        }
                                                    }
                                                }
                                                a += 1;
                                            }
                                        }
                                        'port_c_scope_36148: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < CGlobals::MatDim {
                                                'port_c_scope_36278: {
                                                    en = *eval.offset(n as isize);
                                                    x = (en - CGlobals::ChemP) * Beta;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    r#fn = 1.0f64 / (1.0f64 + exp(x));
                                                    'port_c_scope_36284: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < CGlobals::MatDim {
                                                            'port_c_scope_36288: {
                                                                if n != m {
                                                                    'port_c_scope_36291: {
                                                                        em = *eval
                                                                            .offset(m as isize);
                                                                        x = (em - CGlobals::ChemP)
                                                                            * Beta;
                                                                        if x <= -max_x {
                                                                            x = -max_x;
                                                                        }
                                                                        if max_x <= x {
                                                                            x = max_x;
                                                                        }
                                                                        fm = 1.0f64
                                                                            / (1.0f64 + exp(x));
                                                                        'port_c_scope_36297: {
                                                                            l = 0 as ::core::ffi::c_int;
                                                                            while l
                                                                                < CGlobals::MatDim
                                                                            {
                                                                                'port_c_scope_36301: {
                                                                                    if m != l
                                                                                        && n != l
                                                                                    {
                                                                                        'port_c_scope_36304: {
                                                                                            el = *eval.offset(l as isize);
                                                                                            x = (el - CGlobals::ChemP) * Beta;
                                                                                            if x <= -max_x {
                                                                                                x = -max_x;
                                                                                            }
                                                                                            if max_x
                                                                                                <= x
                                                                                            {
                                                                                                x = max_x;
                                                                                            }
                                                                                            fl = 1.0f64 / (1.0f64 + exp(x));
                                                                                            wln = el - en;
                                                                                            wml = em - el;
                                                                                            wmn = em - en;
                                                                                            fnm = r#fn - fm;
                                                                                            fln = fl - r#fn;
                                                                                            fml = fm - fl;
                                                                                            tmp1 = (2.0f64 * fnm / (wmn - 2.0f64 * omega)
                                                                                                + fln / (wln - omega) + fml / (wml - omega)) / (wln - wml);
                                                                                            rval(n, m, Afull, &raw mut rnm as *mut dcomplex);
                                                                                            rval(m, l, Afull, &raw mut rml as *mut dcomplex);
                                                                                            rval(l, n, Afull, &raw mut rln as *mut dcomplex);
                                                                                            'port_c_scope_36320: {
                                                                                                a = 0 as ::core::ffi::c_int;
                                                                                                while a < 3 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_36324: {
                                                                                                        'port_c_scope_36325: {
                                                                                                            b = 0 as ::core::ffi::c_int;
                                                                                                            while b < 3 as ::core::ffi::c_int {
                                                                                                                'port_c_scope_36329: {
                                                                                                                    'port_c_scope_36330: {
                                                                                                                        c = 0 as ::core::ffi::c_int;
                                                                                                                        while c < 3 as ::core::ffi::c_int {
                                                                                                                            'port_c_scope_36334: {
                                                                                                                                ctmp1 = Cmul(rml[b as usize], rln[c as usize]);
                                                                                                                                ctmp2 = Cmul(rml[c as usize], rln[b as usize]);
                                                                                                                                ctmp3 = Cadd(ctmp1, ctmp2);
                                                                                                                                ctmp4 = Cmul(rnm[a as usize], ctmp3);
                                                                                                                                chi0[a as usize][b as usize][c as usize].r
                                                                                                                                    += ctmp4.r * tmp1;
                                                                                                                                chi0[a as usize][b as usize][c as usize].i
                                                                                                                                    += ctmp4.i * tmp1;
                                                                                                                            }
                                                                                                                            c += 1;
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                                b += 1;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    a += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                                l += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        'port_c_scope_36149: {
                                            a = 0 as ::core::ffi::c_int;
                                            while a < 3 as ::core::ffi::c_int {
                                                'port_c_scope_36153: {
                                                    'port_c_scope_36154: {
                                                        b = 0 as ::core::ffi::c_int;
                                                        while b < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_36158: {
                                                                'port_c_scope_36159: {
                                                                    c = 0 as ::core::ffi::c_int;
                                                                    while c < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_36163: {
                                                                            (*(*(*(*chi_e.offset(a as isize)).offset(b as isize))
                                                                                .offset(c as isize))
                                                                                .offset(p as isize))
                                                                                .r
                                                                                += 0.5f64 * chi0[a as usize][b as usize][c as usize].r
                                                                                    * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                            (*(*(*(*chi_e.offset(a as isize)).offset(b as isize))
                                                                                .offset(c as isize))
                                                                                .offset(p as isize))
                                                                                .i
                                                                                += 0.5f64 * chi0[a as usize][b as usize][c as usize].i
                                                                                    * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                        }
                                                                        c += 1;
                                                                    }
                                                                }
                                                            }
                                                            b += 1;
                                                        }
                                                    }
                                                }
                                                a += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            'port_c_scope_35150: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_35154: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_35156: {
                                            a = 0 as ::core::ffi::c_int;
                                            while a < 3 as ::core::ffi::c_int {
                                                'port_c_scope_36071: {
                                                    'port_c_scope_36072: {
                                                        b = 0 as ::core::ffi::c_int;
                                                        while b < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_36076: {
                                                                'port_c_scope_36077: {
                                                                    c = 0 as ::core::ffi::c_int;
                                                                    while c < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_36081: {
                                                                            chi0[a as usize]
                                                                                [b as usize]
                                                                                [c as usize] =
                                                                                Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                        }
                                                                        c += 1;
                                                                    }
                                                                }
                                                            }
                                                            b += 1;
                                                        }
                                                    }
                                                }
                                                a += 1;
                                            }
                                        }
                                        'port_c_scope_35157: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < CGlobals::MatDim {
                                                'port_c_scope_35293: {
                                                    en = *eval.offset(n as isize);
                                                    x = (en - CGlobals::ChemP) * Beta;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    r#fn = 1.0f64 / (1.0f64 + exp(x));
                                                    'port_c_scope_35299: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < CGlobals::MatDim {
                                                            'port_c_scope_35303: {
                                                                if n != m {
                                                                    'port_c_scope_35306: {
                                                                        em = *eval
                                                                            .offset(m as isize);
                                                                        x = (em - CGlobals::ChemP)
                                                                            * Beta;
                                                                        if x <= -max_x {
                                                                            x = -max_x;
                                                                        }
                                                                        if max_x <= x {
                                                                            x = max_x;
                                                                        }
                                                                        fm = 1.0f64
                                                                            / (1.0f64 + exp(x));
                                                                        wmn = em - en;
                                                                        fnm = r#fn - fm;
                                                                        rval(
                                                                            n,
                                                                            m,
                                                                            Afull,
                                                                            &raw mut rnm
                                                                                as *mut dcomplex,
                                                                        );
                                                                        rval(
                                                                            m,
                                                                            n,
                                                                            Afull,
                                                                            &raw mut rmn
                                                                                as *mut dcomplex,
                                                                        );
                                                                        rval_gg(
                                                                            n,
                                                                            m,
                                                                            eval,
                                                                            omega_gg,
                                                                            Afull,
                                                                            &raw mut rnm_gg
                                                                                as *mut [dcomplex;
                                                                                    3],
                                                                        );
                                                                        rval_gg(
                                                                            m,
                                                                            n,
                                                                            eval,
                                                                            omega_gg,
                                                                            Afull,
                                                                            &raw mut rmn_gg
                                                                                as *mut [dcomplex;
                                                                                    3],
                                                                        );
                                                                        w1 = 2.0f64
                                                                            / (wmn
                                                                                * (wmn
                                                                                    - 2.0f64
                                                                                        * omega));
                                                                        w2 = 1.0f64
                                                                            / (wmn * (wmn - omega));
                                                                        w3 = 1.0f64 / (wmn * wmn)
                                                                            * (1.0f64 / (wmn - omega)
                                                                                - 4.0f64 / (wmn - 2.0f64 * omega));
                                                                        w4 = -1.0f64
                                                                            / (2.0f64
                                                                                * wmn
                                                                                * (wmn - omega));
                                                                        'port_c_scope_35322: {
                                                                            a = 0 as ::core::ffi::c_int;
                                                                            while a < 3 as ::core::ffi::c_int {
                                                                                'port_c_scope_35326: {
                                                                                    'port_c_scope_35327: {
                                                                                        b = 0 as ::core::ffi::c_int;
                                                                                        while b < 3 as ::core::ffi::c_int {
                                                                                            'port_c_scope_35331: {
                                                                                                'port_c_scope_35332: {
                                                                                                    c = 0 as ::core::ffi::c_int;
                                                                                                    while c < 3 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_35336: {
                                                                                                            ctmp1 = Cadd(
                                                                                                                rnm_gg[b as usize][c as usize],
                                                                                                                rmn_gg[c as usize][b as usize],
                                                                                                            );
                                                                                                            ctmp2 = Cmul(rnm[a as usize], ctmp1);
                                                                                                            term1.r = w1 * ctmp2.r;
                                                                                                            term1.i = w1 * ctmp2.i;
                                                                                                            ctmp1 = Cmul(
                                                                                                                rnm_gg[a as usize][c as usize],
                                                                                                                rmn[b as usize],
                                                                                                            );
                                                                                                            ctmp2 = Cmul(
                                                                                                                rnm_gg[a as usize][b as usize],
                                                                                                                rmn[c as usize],
                                                                                                            );
                                                                                                            ctmp3 = Cadd(ctmp1, ctmp2);
                                                                                                            term2.r = w2 * ctmp3.r;
                                                                                                            term2.i = w2 * ctmp3.i;
                                                                                                            Dmnc = *(*omega_gg.offset(c as isize)).offset(m as isize)
                                                                                                                - *(*omega_gg.offset(c as isize)).offset(n as isize);
                                                                                                            Dmnb = *(*omega_gg.offset(b as isize)).offset(m as isize)
                                                                                                                - *(*omega_gg.offset(b as isize)).offset(n as isize);
                                                                                                            ctmp1.r = rmn[b as usize].r * Dmnc
                                                                                                                + rmn[c as usize].r * Dmnb;
                                                                                                            ctmp1.i = rmn[b as usize].i * Dmnc
                                                                                                                + rmn[c as usize].i * Dmnb;
                                                                                                            ctmp2 = Cmul(rnm[a as usize], ctmp1);
                                                                                                            term3.r = w3 * ctmp2.r;
                                                                                                            term3.i = w3 * ctmp2.i;
                                                                                                            ctmp1 = Cmul(
                                                                                                                rnm_gg[b as usize][a as usize],
                                                                                                                rmn[c as usize],
                                                                                                            );
                                                                                                            ctmp2 = Cmul(
                                                                                                                rnm_gg[c as usize][a as usize],
                                                                                                                rmn[b as usize],
                                                                                                            );
                                                                                                            ctmp3 = Cadd(ctmp1, ctmp2);
                                                                                                            term4.r = w4 * ctmp3.r;
                                                                                                            term4.i = w4 * ctmp3.i;
                                                                                                            chi0[a as usize][b as usize][c as usize].r
                                                                                                                += fnm * (term1.r + term2.r + term3.r + term4.r);
                                                                                                            chi0[a as usize][b as usize][c as usize].i
                                                                                                                += fnm * (term1.i + term2.i + term3.i + term4.i);
                                                                                                        }
                                                                                                        c += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            b += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                a += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        'port_c_scope_35158: {
                                            a = 0 as ::core::ffi::c_int;
                                            while a < 3 as ::core::ffi::c_int {
                                                'port_c_scope_35162: {
                                                    'port_c_scope_35163: {
                                                        b = 0 as ::core::ffi::c_int;
                                                        while b < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_35167: {
                                                                'port_c_scope_35168: {
                                                                    c = 0 as ::core::ffi::c_int;
                                                                    while c < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_35172: {
                                                                            (*(*(*(*chi_i.offset(a as isize)).offset(b as isize))
                                                                                .offset(c as isize))
                                                                                .offset(p as isize))
                                                                                .r
                                                                                += -0.5f64 * chi0[a as usize][b as usize][c as usize].i
                                                                                    * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                            (*(*(*(*chi_i.offset(a as isize)).offset(b as isize))
                                                                                .offset(c as isize))
                                                                                .offset(p as isize))
                                                                                .i
                                                                                += 0.5f64 * chi0[a as usize][b as usize][c as usize].r
                                                                                    * *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
                                                                        }
                                                                        c += 1;
                                                                    }
                                                                }
                                                            }
                                                            b += 1;
                                                        }
                                                    }
                                                }
                                                a += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                tmp1 = 1.0f64 / (CGlobals::tweight * Cell_Volume);
                'port_c_scope_34982: {
                    a = 0 as ::core::ffi::c_int;
                    while a < 3 as ::core::ffi::c_int {
                        'port_c_scope_34986: {
                            'port_c_scope_34987: {
                                b = 0 as ::core::ffi::c_int;
                                while b < 3 as ::core::ffi::c_int {
                                    'port_c_scope_34991: {
                                        'port_c_scope_34992: {
                                            c = 0 as ::core::ffi::c_int;
                                            while c < 3 as ::core::ffi::c_int {
                                                'port_c_scope_34996: {
                                                    'port_c_scope_34997: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < Ng {
                                                            'port_c_scope_35001: {
                                                                (*(*(*(*chi_e
                                                                    .offset(a as isize))
                                                                .offset(b as isize))
                                                                .offset(c as isize))
                                                                .offset(p as isize))
                                                                .r *= tmp1;
                                                                (*(*(*(*chi_e
                                                                    .offset(a as isize))
                                                                .offset(b as isize))
                                                                .offset(c as isize))
                                                                .offset(p as isize))
                                                                .i *= tmp1;
                                                                (*(*(*(*chi_i
                                                                    .offset(a as isize))
                                                                .offset(b as isize))
                                                                .offset(c as isize))
                                                                .offset(p as isize))
                                                                .r *= tmp1;
                                                                (*(*(*(*chi_i
                                                                    .offset(a as isize))
                                                                .offset(b as isize))
                                                                .offset(c as isize))
                                                                .offset(p as isize))
                                                                .i *= tmp1;
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                c += 1;
                                            }
                                        }
                                    }
                                    b += 1;
                                }
                            }
                        }
                        a += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    a = 0 as ::core::ffi::c_int;
    b = 1 as ::core::ffi::c_int;
    c = 2 as ::core::ffi::c_int;
    'port_c_scope_34264: {
        p = 0 as ::core::ffi::c_int;
        while p < Ng {
            'port_c_scope_34851: {
                omega = omega_min + p as ::core::ffi::c_double * domega;
                printf(
                    b"%15.12f %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    omega,
                    (*(*(*(*chi_e.offset(a as isize)).offset(b as isize)).offset(c as isize))
                        .offset(p as isize))
                    .r + 0.0f64
                        * (*(*(*(*chi_i.offset(a as isize)).offset(b as isize))
                            .offset(c as isize))
                        .offset(p as isize))
                        .r,
                    (*(*(*(*chi_e.offset(a as isize)).offset(b as isize)).offset(c as isize))
                        .offset(p as isize))
                    .i + 0.0f64
                        * (*(*(*(*chi_i.offset(a as isize)).offset(b as isize))
                            .offset(c as isize))
                        .offset(p as isize))
                        .i,
                );
            }
            p += 1;
        }
    }
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
    'port_c_scope_34267: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_34820: {
                free(*Afull.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Afull as *mut ::core::ffi::c_void);
    'port_c_scope_34269: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_34764: {
                'port_c_scope_34765: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_34780: {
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
    'port_c_scope_34271: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_34708: {
                'port_c_scope_34709: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_34724: {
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
    'port_c_scope_34273: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_34652: {
                'port_c_scope_34653: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_34668: {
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
    'port_c_scope_34275: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_34595: {
                'port_c_scope_34596: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_34612: {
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
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_34281: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_34538: {
                free(*omega_gg.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(omega_gg as *mut ::core::ffi::c_void);
    'port_c_scope_34283: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_34509: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_34285: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_34479: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
    'port_c_scope_34287: {
        a = 0 as ::core::ffi::c_int;
        while a < 3 as ::core::ffi::c_int {
            'port_c_scope_34392: {
                'port_c_scope_34393: {
                    b = 0 as ::core::ffi::c_int;
                    while b < 3 as ::core::ffi::c_int {
                        'port_c_scope_34408: {
                            'port_c_scope_34409: {
                                c = 0 as ::core::ffi::c_int;
                                while c < 3 as ::core::ffi::c_int {
                                    'port_c_scope_34428: {
                                        free(
                                            *(*(*chi_e.offset(a as isize)).offset(b as isize))
                                                .offset(c as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    c += 1;
                                }
                            }
                            free(*(*chi_e.offset(a as isize)).offset(b as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        b += 1;
                    }
                }
                free(*chi_e.offset(a as isize) as *mut ::core::ffi::c_void);
            }
            a += 1;
        }
    }
    free(chi_e as *mut ::core::ffi::c_void);
    'port_c_scope_34289: {
        a = 0 as ::core::ffi::c_int;
        while a < 3 as ::core::ffi::c_int {
            'port_c_scope_34302: {
                'port_c_scope_34303: {
                    b = 0 as ::core::ffi::c_int;
                    while b < 3 as ::core::ffi::c_int {
                        'port_c_scope_34319: {
                            'port_c_scope_34320: {
                                c = 0 as ::core::ffi::c_int;
                                while c < 3 as ::core::ffi::c_int {
                                    'port_c_scope_34340: {
                                        free(
                                            *(*(*chi_i.offset(a as isize)).offset(b as isize))
                                                .offset(c as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    c += 1;
                                }
                            }
                            free(*(*chi_i.offset(a as isize)).offset(b as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        b += 1;
                    }
                }
                free(*chi_i.offset(a as isize) as *mut ::core::ffi::c_void);
            }
            a += 1;
        }
    }
    free(chi_i as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn rval(
    mut n: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
    mut Afull: *mut *mut dcomplex,
    mut r: *mut dcomplex,
) -> ::core::mem::MaybeUninit<dcomplex> {
    (*r.offset(0 as ::core::ffi::c_int as isize)).r = (*(*Afull
        .offset(0 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .r;
    (*r.offset(1 as ::core::ffi::c_int as isize)).r = (*(*Afull
        .offset(1 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .r;
    (*r.offset(2 as ::core::ffi::c_int as isize)).r = (*(*Afull
        .offset(2 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .r;
    (*r.offset(0 as ::core::ffi::c_int as isize)).i = (*(*Afull
        .offset(0 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .i;
    (*r.offset(1 as ::core::ffi::c_int as isize)).i = (*(*Afull
        .offset(1 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .i;
    (*r.offset(2 as ::core::ffi::c_int as isize)).i = (*(*Afull
        .offset(2 as ::core::ffi::c_int as isize))
    .offset((m * CGlobals::MatDim + n) as isize))
    .i;
    // Every original caller discards this non-void fallthrough result.
    ::core::mem::MaybeUninit::uninit()
}
pub unsafe extern "C" fn rval_gg(
    mut n: ::core::ffi::c_int,
    mut m: ::core::ffi::c_int,
    mut eval: *mut ::core::ffi::c_double,
    mut omega_gg: *mut *mut ::core::ffi::c_double,
    mut Afull: *mut *mut dcomplex,
    mut r_gg: *mut [dcomplex; 3],
) -> ::core::mem::MaybeUninit<dcomplex> {
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut Dmna: ::core::ffi::c_double = 0.;
    let mut Dmnb: ::core::ffi::c_double = 0.;
    let mut wnm: ::core::ffi::c_double = 0.;
    let mut wlm: ::core::ffi::c_double = 0.;
    let mut wnl: ::core::ffi::c_double = 0.;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    'port_c_scope_7086: {
        b = 0 as ::core::ffi::c_int;
        while b < 3 as ::core::ffi::c_int {
            'port_c_scope_7090: {
                'port_c_scope_7091: {
                    a = 0 as ::core::ffi::c_int;
                    while a < 3 as ::core::ffi::c_int {
                        'port_c_scope_7095: {
                            Dmnb = *(*omega_gg.offset(b as isize)).offset(m as isize)
                                - *(*omega_gg.offset(b as isize)).offset(n as isize);
                            Dmna = *(*omega_gg.offset(a as isize)).offset(m as isize)
                                - *(*omega_gg.offset(a as isize)).offset(n as isize);
                            wnm = *eval.offset(n as isize) - *eval.offset(m as isize);
                            (*r_gg.offset(b as isize))[a as usize].r = ((*(*Afull
                                .offset(a as isize))
                            .offset((m * CGlobals::MatDim + n) as isize))
                            .r * Dmnb
                                + (*(*Afull.offset(b as isize))
                                    .offset((m * CGlobals::MatDim + n) as isize))
                                .r * Dmna)
                                / wnm;
                            (*r_gg.offset(b as isize))[a as usize].i = ((*(*Afull
                                .offset(a as isize))
                            .offset((m * CGlobals::MatDim + n) as isize))
                            .i * Dmnb
                                + (*(*Afull.offset(b as isize))
                                    .offset((m * CGlobals::MatDim + n) as isize))
                                .i * Dmna)
                                / wnm;
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_7102: {
                                l = 0 as ::core::ffi::c_int;
                                while l < CGlobals::MatDim {
                                    'port_c_scope_7147: {
                                        wlm = *eval.offset(l as isize) - *eval.offset(m as isize);
                                        wnl = *eval.offset(n as isize) - *eval.offset(l as isize);
                                        ctmp1 = Cmul(
                                            *(*Afull.offset(a as isize))
                                                .offset((l * CGlobals::MatDim + n) as isize),
                                            *(*Afull.offset(b as isize))
                                                .offset((m * CGlobals::MatDim + l) as isize),
                                        );
                                        ctmp2 = Cmul(
                                            *(*Afull.offset(b as isize))
                                                .offset((l * CGlobals::MatDim + n) as isize),
                                            *(*Afull.offset(a as isize))
                                                .offset((m * CGlobals::MatDim + l) as isize),
                                        );
                                        csum.r += wlm * ctmp1.r - wnl * ctmp2.r;
                                        csum.i += wlm * ctmp1.i - wnl * ctmp2.i;
                                    }
                                    l += 1;
                                }
                            }
                            (*r_gg.offset(b as isize))[a as usize].r += -csum.i / wnm;
                            (*r_gg.offset(b as isize))[a as usize].i += csum.r / wnm;
                        }
                        a += 1;
                    }
                }
            }
            b += 1;
        }
    }
    // Every original caller discards this non-void fallthrough result.
    ::core::mem::MaybeUninit::uninit()
}
pub unsafe extern "C" fn Check_Anti_Hermiticity(
    mut spin: ::core::ffi::c_int,
    mut A11: *mut *mut *mut dcomplex,
    mut A12: *mut *mut *mut dcomplex,
    mut A21: *mut *mut *mut dcomplex,
    mut A22: *mut *mut *mut dcomplex,
) {
    let mut p: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut sum11: ::core::ffi::c_double = 0.;
    let mut sum12: ::core::ffi::c_double = 0.;
    let mut sum21: ::core::ffi::c_double = 0.;
    let mut sum22: ::core::ffi::c_double = 0.;
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    sum11 = 0.0f64;
    'port_c_scope_25618: {
        p = 0 as ::core::ffi::c_int;
        while p < 3 as ::core::ffi::c_int {
            'port_c_scope_26626: {
                'port_c_scope_26627: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] {
                        'port_c_scope_26631: {
                            'port_c_scope_26632: {
                                j = i;
                                while j < CGlobals::No[spin as usize] {
                                    'port_c_scope_26636: {
                                        ctmp1.r = (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .r + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .r;
                                        ctmp1.i = (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .i + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                        .i;
                                        ctmp2.r = (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((i * CGlobals::No[spin as usize] + j) as isize))
                                        .r + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((i * CGlobals::No[spin as usize] + j) as isize))
                                        .r;
                                        ctmp2.i = (*(*(*A11
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((i * CGlobals::No[spin as usize] + j) as isize))
                                        .i + (*(*(*A11
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(p as isize))
                                        .offset((i * CGlobals::No[spin as usize] + j) as isize))
                                        .i;
                                        sum11 += fabs(ctmp1.r - ctmp2.r) + fabs(ctmp1.i + ctmp2.i);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            p += 1;
        }
    }
    printf(
        b"sum11=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum11,
    );
    printf(b"A11.r\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25622: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_26456: {
                'port_c_scope_26457: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_26467: {
                            ctmp1.r = (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r + (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i + (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.r,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    printf(b"A11.i\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25625: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_26294: {
                'port_c_scope_26295: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_26305: {
                            ctmp1.r = (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r + (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i + (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.i,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    printf(b"A12.r\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25628: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_26132: {
                'port_c_scope_26133: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_26143: {
                            ctmp1.r = (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.r,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    printf(b"A12.i\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25631: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_25970: {
                'port_c_scope_25971: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_25981: {
                            ctmp1.r = (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::No[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.i,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    printf(b"A21.r\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25634: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_25808: {
                'port_c_scope_25809: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_25819: {
                            ctmp1.r = (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .r + (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .i + (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.r,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    printf(b"A21.i\n\0" as *const u8 as *const ::core::ffi::c_char);
    p = 0 as ::core::ffi::c_int;
    'port_c_scope_25637: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_25641: {
                'port_c_scope_25642: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_25652: {
                            ctmp1.r = (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .r + (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .r;
                            ctmp1.i = (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .i + (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset((j * CGlobals::Nuo[spin as usize] + i) as isize))
                            .i;
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                ctmp1.i,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn Linear_Opt_Conductivity_Berry_Connection() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut ln: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut Ng: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut omega_min: ::core::ffi::c_double = 0.;
    let mut omega_max: ::core::ffi::c_double = 0.;
    let mut domega: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut eta: ::core::ffi::c_double = 0.;
    let mut A12: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A21: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A12A21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut sigma: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    Ng = 1000 as ::core::ffi::c_int;
    omega_min = 0.0f64;
    omega_max = 10.0f64 / eV2Hartree;
    domega = (omega_max - omega_min) / (Ng - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    eta = 0.2f64 / eV2Hartree;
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
    A12 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_32790: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_34056: {
                let fresh32 = &raw mut *A12.offset(m as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_34058: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_34062: {
                            let fresh33 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh33 = malloc(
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
    'port_c_scope_32792: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_33984: {
                let fresh34 = &raw mut *A21.offset(m as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_33986: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33990: {
                            let fresh35 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh35 = malloc(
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
    A12A21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Nomax as size_t)
            .wrapping_mul(CGlobals::Nomax as size_t),
    ) as *mut dcomplex;
    sigma = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(9 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_32795: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_33903: {
                let fresh36 = &raw mut *sigma.offset(i as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ng as size_t),
                ) as *mut dcomplex;
                'port_c_scope_33905: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng {
                        'port_c_scope_33909: {
                            *(*sigma.offset(i as isize)).offset(j as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    ));
    'port_c_scope_32798: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33049: {
                'port_c_scope_33050: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_33171: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A12_A21(spin, k1, k2, k3, WF, eval, A12, A21);
                            'port_c_scope_33178: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_33631: {
                                        'port_c_scope_33632: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize]
                                                * CGlobals::Nuo[spin as usize]
                                            {
                                                'port_c_scope_33636: {
                                                    (*(*(*A12.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r += (*(*(*A12.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                    (*(*(*A12.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i += (*(*(*A12.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                    (*(*(*A21.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r += (*(*(*A21.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                    (*(*(*A21.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i += (*(*(*A21.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_33179: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_33183: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_33185: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 3 as ::core::ffi::c_int {
                                                'port_c_scope_33189: {
                                                    'port_c_scope_33190: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_33194: {
                                                                csum = Complex(0.0f64, 0.0f64);
                                                                'port_c_scope_33196: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_33258: {
                                                                            em = *eval
                                                                                .offset(m as isize);
                                                                            'port_c_scope_33260: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < CGlobals::Nuo
                                                                                    [spin as usize]
                                                                                {
                                                                                    'port_c_scope_33264: {
                                                                                        ln = CGlobals::No[spin as usize] + n;
                                                                                        en = *eval.offset(ln as isize);
                                                                                        ctmp1.r = (*(*(*A12
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                            .r
                                                                                            * (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                                                                                .r
                                                                                            - (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                                .i
                                                                                                * (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(j as isize))
                                                                                                    .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                                                                                    .i;
                                                                                        ctmp1.i = (*(*(*A12
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                            .r
                                                                                            * (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                                                                                .i
                                                                                            + (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                                .i
                                                                                                * (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(j as isize))
                                                                                                    .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                                                                                    .r;
                                                                                        ctmp2.r = omega + em - en;
                                                                                        ctmp2.i =
                                                                                            eta;
                                                                                        ctmp3 = Cdiv(ctmp1, ctmp2);
                                                                                        csum.r += (em - en) * ctmp3.r;
                                                                                        csum.i += (em - en) * ctmp3.i;
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                                (*(*sigma.offset(
                                                                    (j * 3 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .r += csum.r
                                                                    * *CGlobals::T_k_op
                                                                        .offset(kloop as isize)
                                                                        as ::core::ffi::c_double;
                                                                (*(*sigma.offset(
                                                                    (j * 3 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .i += csum.i
                                                                    * *CGlobals::T_k_op
                                                                        .offset(kloop as isize)
                                                                        as ::core::ffi::c_double;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                tmp1 = conductivity_unit / (CGlobals::tweight * Cell_Volume);
                'port_c_scope_33052: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33056: {
                            'port_c_scope_33057: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_33061: {
                                        'port_c_scope_33062: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < Ng {
                                                'port_c_scope_33066: {
                                                    ctmp1 = *(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize);
                                                    (*(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize))
                                                    .r = ctmp1.i * tmp1;
                                                    (*(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize))
                                                    .i = -ctmp1.r * tmp1;
                                                }
                                                p += 1;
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
    'port_c_scope_32799: {
        p = 0 as ::core::ffi::c_int;
        while p < Ng {
            'port_c_scope_32992: {
                omega = omega_min + p as ::core::ffi::c_double * domega;
                printf(
                    b"%15.12f %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    omega,
                    (*(*sigma.offset(0 as ::core::ffi::c_int as isize)).offset(p as isize)).r,
                    (*(*sigma.offset(0 as ::core::ffi::c_int as isize)).offset(p as isize)).i,
                );
            }
            p += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_32804: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32915: {
                'port_c_scope_32916: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32931: {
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
    'port_c_scope_32806: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32858: {
                'port_c_scope_32859: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32875: {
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
    free(A12A21 as *mut ::core::ffi::c_void);
    'port_c_scope_32809: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_32821: {
                free(*sigma.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(sigma as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Linear_Opt_Conductivity() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut Ng: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eta: ::core::ffi::c_double = 0.;
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut omega_min: ::core::ffi::c_double = 0.;
    let mut omega_max: ::core::ffi::c_double = 0.;
    let mut domega: ::core::ffi::c_double = 0.;
    let mut em: ::core::ffi::c_double = 0.;
    let mut en: ::core::ffi::c_double = 0.;
    let mut fm: ::core::ffi::c_double = 0.;
    let mut r#fn: ::core::ffi::c_double = 0.;
    let mut Beta: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut vtmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut P: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut sigma: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    Ng = 1000 as ::core::ffi::c_int;
    omega_min = 0.0f64;
    omega_max = 10.0f64 / eV2Hartree;
    domega = (omega_max - omega_min) / (Ng - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    eta = 0.2f64 / eV2Hartree;
    Beta = 10000.0f64;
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
    P = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_31657: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_32641: {
                let fresh30 = &raw mut *P.offset(i as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    sigma = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(9 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_31659: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_32575: {
                let fresh31 = &raw mut *sigma.offset(i as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ng as size_t),
                ) as *mut dcomplex;
                'port_c_scope_32577: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng {
                        'port_c_scope_32581: {
                            *(*sigma.offset(i as isize)).offset(j as isize) =
                                Complex(0.0f64, 0.0f64);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut vtmp as *mut ::core::ffi::c_double,
    ));
    'port_c_scope_31662: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_31820: {
                'port_c_scope_31821: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_31943: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_Momentum_Matrix(spin, k1, k2, k3, WF, eval, P);
                            'port_c_scope_31950: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_31954: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_31956: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 3 as ::core::ffi::c_int {
                                                'port_c_scope_31960: {
                                                    'port_c_scope_31961: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_31965: {
                                                                csum = Complex(0.0f64, 0.0f64);
                                                                'port_c_scope_31967: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < CGlobals::MatDim {
                                                                        'port_c_scope_32029: {
                                                                            em = *eval
                                                                                .offset(m as isize);
                                                                            x = (em
                                                                                - CGlobals::ChemP)
                                                                                * Beta;
                                                                            if x <= -max_x {
                                                                                x = -max_x;
                                                                            }
                                                                            if max_x <= x {
                                                                                x = max_x;
                                                                            }
                                                                            fm = 1.0f64
                                                                                / (1.0f64 + exp(x));
                                                                            'port_c_scope_32035: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < CGlobals::MatDim {
                                                                                    'port_c_scope_32039: {
                                                                                        if m != n {
                                                                                            'port_c_scope_32042: {
                                                                                                en = *eval.offset(n as isize);
                                                                                                x = (en - CGlobals::ChemP) * Beta;
                                                                                                if x <= -max_x {
                                                                                                    x = -max_x;
                                                                                                }
                                                                                                if max_x <= x {
                                                                                                    x = max_x;
                                                                                                }
                                                                                                r#fn = 1.0f64 / (1.0f64 + exp(x));
                                                                                                ctmp1.r = (*(*P.offset(i as isize))
                                                                                                    .offset((n * CGlobals::MatDim + m) as isize))
                                                                                                    .r
                                                                                                    * (*(*P.offset(j as isize))
                                                                                                        .offset((m * CGlobals::MatDim + n) as isize))
                                                                                                        .r
                                                                                                    - (*(*P.offset(i as isize))
                                                                                                        .offset((n * CGlobals::MatDim + m) as isize))
                                                                                                        .i
                                                                                                        * (*(*P.offset(j as isize))
                                                                                                            .offset((m * CGlobals::MatDim + n) as isize))
                                                                                                            .i;
                                                                                                ctmp1.i = (*(*P.offset(i as isize))
                                                                                                    .offset((n * CGlobals::MatDim + m) as isize))
                                                                                                    .r
                                                                                                    * (*(*P.offset(j as isize))
                                                                                                        .offset((m * CGlobals::MatDim + n) as isize))
                                                                                                        .i
                                                                                                    + (*(*P.offset(i as isize))
                                                                                                        .offset((n * CGlobals::MatDim + m) as isize))
                                                                                                        .i
                                                                                                        * (*(*P.offset(j as isize))
                                                                                                            .offset((m * CGlobals::MatDim + n) as isize))
                                                                                                            .r;
                                                                                                ctmp2.r = omega + em - en;
                                                                                                ctmp2.i = eta;
                                                                                                ctmp3 = Cdiv(ctmp1, ctmp2);
                                                                                                csum.r += (fm - r#fn) / (em - en + 1.0e-13f64) * ctmp3.r;
                                                                                                csum.i += (fm - r#fn) / (em - en + 1.0e-13f64) * ctmp3.i;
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
                                                                (*(*sigma.offset(
                                                                    (j * 3 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .r += csum.r
                                                                    * *CGlobals::T_k_op
                                                                        .offset(kloop as isize)
                                                                        as ::core::ffi::c_double;
                                                                (*(*sigma.offset(
                                                                    (j * 3 as ::core::ffi::c_int
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .offset(p as isize))
                                                                .i += csum.i
                                                                    * *CGlobals::T_k_op
                                                                        .offset(kloop as isize)
                                                                        as ::core::ffi::c_double;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                tmp1 = conductivity_unit / (CGlobals::tweight * Cell_Volume);
                'port_c_scope_31823: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_31827: {
                            'port_c_scope_31828: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_31832: {
                                        'port_c_scope_31833: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < Ng {
                                                'port_c_scope_31837: {
                                                    ctmp1 = *(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize);
                                                    (*(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize))
                                                    .r = ctmp1.i * tmp1;
                                                    (*(*sigma.offset(
                                                        (j * 3 as ::core::ffi::c_int + i) as isize,
                                                    ))
                                                    .offset(p as isize))
                                                    .i = -ctmp1.r * tmp1;
                                                }
                                                p += 1;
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
    'port_c_scope_31663: {
        p = 0 as ::core::ffi::c_int;
        while p < Ng {
            'port_c_scope_31762: {
                omega = omega_min + p as ::core::ffi::c_double * domega;
                printf(
                    b"%15.12f %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    omega,
                    (*(*sigma.offset(0 as ::core::ffi::c_int as isize)).offset(p as isize)).r,
                    (*(*sigma.offset(0 as ::core::ffi::c_int as isize)).offset(p as isize)).i,
                );
            }
            p += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_31668: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_31712: {
                free(*P.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(P as *mut ::core::ffi::c_void);
    'port_c_scope_31670: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_31682: {
                free(*sigma.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(sigma as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Chern_Number() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ChernNum0: [[[::core::ffi::c_double; 3]; 3]; 2] = [[[0.; 3]; 3]; 2];
    let mut ChernNum: [[[::core::ffi::c_double; 3]; 3]; 2] = [[[0.; 3]; 3]; 2];
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A12: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A21: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut A12A21: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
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
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    A12 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_30631: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_31513: {
                let fresh26 = &raw mut *A12.offset(m as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_31515: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_31519: {
                            let fresh27 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh27 = malloc(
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
    'port_c_scope_30633: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_31441: {
                let fresh28 = &raw mut *A21.offset(m as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_31443: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_31447: {
                            let fresh29 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh29 = malloc(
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
    A12A21 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Nomax as size_t)
            .wrapping_mul(CGlobals::Nomax as size_t),
    ) as *mut dcomplex;
    'port_c_scope_30635: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_31358: {
                'port_c_scope_31359: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_31363: {
                            'port_c_scope_31364: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_31368: {
                                        ChernNum0[spin as usize][i as usize][j as usize] = 0.0f64;
                                        ChernNum[spin as usize][i as usize][j as usize] = 0.0f64;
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
    'port_c_scope_30636: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_30916: {
                'port_c_scope_30917: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_30921: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A12_A21(spin, k1, k2, k3, WF, eval, A12, A21);
                            'port_c_scope_30928: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_31116: {
                                        'port_c_scope_31117: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize]
                                                * CGlobals::Nuo[spin as usize]
                                            {
                                                'port_c_scope_31121: {
                                                    (*(*(*A12.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r += (*(*(*A12.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                    (*(*(*A12.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i += (*(*(*A12.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                    (*(*(*A21.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r += (*(*(*A21.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                    (*(*(*A21.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i += (*(*(*A21.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_30929: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_30933: {
                                        'port_c_scope_30934: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 3 as ::core::ffi::c_int {
                                                'port_c_scope_30938: {
                                                    m = CGlobals::No[spin as usize];
                                                    n = CGlobals::No[spin as usize];
                                                    k = CGlobals::Nuo[spin as usize];
                                                    zgemm_(
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        b"N\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut m,
                                                        &raw mut n,
                                                        &raw mut k,
                                                        &raw mut alpha,
                                                        *(*A12.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(i as isize),
                                                        &raw mut m,
                                                        *(*A21.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(j as isize),
                                                        &raw mut k,
                                                        &raw mut beta,
                                                        A12A21,
                                                        &raw mut m,
                                                    );
                                                    sum = 0.0f64;
                                                    'port_c_scope_30944: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l < CGlobals::No[spin as usize] {
                                                            'port_c_scope_30981: {
                                                                sum += (*A12A21.offset(
                                                                    (l * CGlobals::No
                                                                        [spin as usize]
                                                                        + l)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    ChernNum0[spin as usize][i as usize]
                                                        [j as usize] += sum
                                                        * *CGlobals::T_k_op.offset(kloop as isize)
                                                            as ::core::ffi::c_double
                                                        / (2.0f64 * PI);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_30637: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30851: {
                'port_c_scope_30852: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_30856: {
                            ChernNum[0 as ::core::ffi::c_int as usize][i as usize][j as usize] =
                                ChernNum0[0 as ::core::ffi::c_int as usize][i as usize][j as usize]
                                    - ChernNum0[0 as ::core::ffi::c_int as usize][j as usize]
                                        [i as usize];
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_30638: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30800: {
                'port_c_scope_30801: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_30805: {
                            printf(
                                b"Chern Number i=%2d j=%2d CN=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i,
                                j,
                                ChernNum[0 as ::core::ffi::c_int as usize][i as usize][j as usize],
                            );
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
    'port_c_scope_30643: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_30723: {
                'port_c_scope_30724: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30739: {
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
    'port_c_scope_30645: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_30665: {
                'port_c_scope_30666: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30682: {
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
    free(A12A21 as *mut ::core::ffi::c_void);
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
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum00: ::core::ffi::c_double = 0.;
    let mut sum01: ::core::ffi::c_double = 0.;
    let mut sum02: ::core::ffi::c_double = 0.;
    let mut sum10: ::core::ffi::c_double = 0.;
    let mut sum11: ::core::ffi::c_double = 0.;
    let mut sum12: ::core::ffi::c_double = 0.;
    let mut A11: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_28335: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_30547: {
                let fresh24 = &raw mut *A11.offset(m as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_30549: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30553: {
                            let fresh25 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh25 = malloc(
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
    Calc_Guiding_Functions_1(CGlobals::PF1);
    Calc_FR_1(CGlobals::PF1);
    'port_c_scope_28342: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_30434: {
                'port_c_scope_30435: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int {
                        'port_c_scope_30439: {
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
    'port_c_scope_28343: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_29965: {
                'port_c_scope_29966: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_29970: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A11(spin, k1, k2, k3, WF, eval, CGlobals::PF1, A11);
                            sum00 = 0.0f64;
                            sum01 = 0.0f64;
                            sum02 = 0.0f64;
                            'port_c_scope_29980: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_30242: {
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
                            'port_c_scope_29987: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_30082: {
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
    'port_c_scope_28344: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_29833: {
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
    'port_c_scope_28345: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_29474: {
                'port_c_scope_29475: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_29715: {
                            tmp = (Pol2[spin as usize][0 as ::core::ffi::c_int as usize]
                                * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][1 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][2 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            while tmp < 0.0f64 {
                                'port_c_scope_29740: {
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
        'port_c_scope_29365: {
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
    'port_c_scope_28424: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28468: {
                'port_c_scope_28469: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28485: {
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
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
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
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    nkpath = 4 as ::core::ffi::c_int;
    kpath_s = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(nkpath as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_26923: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_28290: {
                let fresh20 = &raw mut *kpath_s.offset(i as isize);
                *fresh20 = malloc(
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
    'port_c_scope_26925: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_28252: {
                let fresh21 = &raw mut *kpath_e.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_26927: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28180: {
                let fresh22 = &raw mut *A11.offset(m as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28182: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28186: {
                            let fresh23 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh23 = malloc(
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
    Calc_Guiding_Functions_1(CGlobals::PF1);
    Calc_FR_1(CGlobals::PF1);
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
    'port_c_scope_26961: {
        p = 0 as ::core::ffi::c_int;
        while p < nkpath {
            'port_c_scope_27122: {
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
                'port_c_scope_27135: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop <= Nk {
                        'port_c_scope_27139: {
                            k1 = xs
                                + kloop as ::core::ffi::c_double * dx / Nk as ::core::ffi::c_double;
                            k2 = ys
                                + kloop as ::core::ffi::c_double * dy / Nk as ::core::ffi::c_double;
                            k3 = zs
                                + kloop as ::core::ffi::c_double * dz / Nk as ::core::ffi::c_double;
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A11(spin, k1, k2, k3, WF, eval, CGlobals::PF1, A11);
                            sum0 = 0.0f64;
                            sum1 = 0.0f64;
                            sum2 = 0.0f64;
                            'port_c_scope_27149: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_27178: {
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
    'port_c_scope_26962: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_27099: {
                free(*kpath_s.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_s as *mut ::core::ffi::c_void);
    'port_c_scope_26964: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_27068: {
                free(*kpath_e.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_e as *mut ::core::ffi::c_void);
    'port_c_scope_26966: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_27010: {
                'port_c_scope_27011: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_27027: {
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
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_FR_1(mut PF1: *mut *mut ::core::ffi::c_double) {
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
    let mut p: ::core::ffi::c_int = 0;
    let mut Ra: ::core::ffi::c_int = 0;
    let mut Rb: ::core::ffi::c_int = 0;
    let mut Rc: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut S0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut PA1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut U1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    Ra = CGlobals::Nk1 / 2 as ::core::ffi::c_int;
    Rb = CGlobals::Nk2 / 2 as ::core::ffi::c_int;
    Rc = CGlobals::Nk3 / 2 as ::core::ffi::c_int;
    S0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    PA1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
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
    U1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10829: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_10897: {
                'port_c_scope_10898: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_12424: {
                            'port_c_scope_12425: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_12429: {
                                        'port_c_scope_12430: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_12434: {
                                                    'port_c_scope_12435: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_12439: {
                                                                'port_c_scope_12440: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_12444: {
                                                                            *(*(*(*(*CGlobals::FR1
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) = 0.0f64;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                l3 += 1;
                                            }
                                        }
                                    }
                                    l2 += 1;
                                }
                            }
                        }
                        l1 += 1;
                    }
                }
                'port_c_scope_10899: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_11027: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_11034: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_11338: {
                                        'port_c_scope_11339: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::No[spin as usize] {
                                                'port_c_scope_11343: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_11346: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_11395: {
                                                                sum0 += *(*PF1
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                                sum1 += *(*PF1
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    (*PA1.offset(
                                                        (p * CGlobals::No[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .r = sum0;
                                                    (*PA1.offset(
                                                        (p * CGlobals::No[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .i = -sum1;
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                            Polar_Decompose(CGlobals::No[spin as usize], PA1, U1);
                            m = CGlobals::MatDim;
                            n = CGlobals::No[spin as usize];
                            k = CGlobals::No[spin as usize];
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut m,
                                &raw mut n,
                                &raw mut k,
                                &raw mut alpha,
                                WF.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
                                &raw mut m,
                                U1,
                                &raw mut k,
                                &raw mut beta,
                                PA1,
                                &raw mut m,
                            );
                            'port_c_scope_11040: {
                                l1 = -Ra;
                                while l1 <= Ra {
                                    'port_c_scope_11044: {
                                        'port_c_scope_11045: {
                                            l2 = -Rb;
                                            while l2 <= Rb {
                                                'port_c_scope_11049: {
                                                    'port_c_scope_11050: {
                                                        l3 = -Rc;
                                                        while l3 <= Rc {
                                                            'port_c_scope_11054: {
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_11058: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_11062: {
                                                                            'port_c_scope_11063: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_11067: {
                                                                                        tmp = (*PA1.offset((j * CGlobals::MatDim + i) as isize)).r * co
                                                                                            - (*PA1.offset((j * CGlobals::MatDim + i) as isize)).i * si;
                                                                                        *(*(*(*(*CGlobals::FR1.offset(spin as isize))
                                                                                            .offset((l1 + Ra) as isize))
                                                                                            .offset((l2 + Rb) as isize))
                                                                                            .offset((l3 + Rc) as isize))
                                                                                            .offset((j * CGlobals::MatDim + i) as isize)
                                                                                            += *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double
                                                                                                * tmp;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            l3 += 1;
                                                        }
                                                    }
                                                }
                                                l2 += 1;
                                            }
                                        }
                                    }
                                    l1 += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                'port_c_scope_10900: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_10904: {
                            'port_c_scope_10905: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_10909: {
                                        'port_c_scope_10910: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_10914: {
                                                    'port_c_scope_10915: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_10919: {
                                                                'port_c_scope_10920: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_10924: {
                                                                            *(*(*(*(*CGlobals::FR1
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) /= CGlobals::tweight;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                l3 += 1;
                                            }
                                        }
                                    }
                                    l2 += 1;
                                }
                            }
                        }
                        l1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(S0 as *mut ::core::ffi::c_void);
    free(PA1 as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(U1 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_FR_1_2(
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
    let mut p: ::core::ffi::c_int = 0;
    let mut Ra: ::core::ffi::c_int = 0;
    let mut Rb: ::core::ffi::c_int = 0;
    let mut Rc: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut S0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut PA1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut PA2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut U1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut U2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alpha: dcomplex = dcomplex {
        r: 1.0f64,
        i: 0.0f64,
    };
    let mut beta: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    Ra = CGlobals::Nk1 / 2 as ::core::ffi::c_int;
    Rb = CGlobals::Nk2 / 2 as ::core::ffi::c_int;
    Rc = CGlobals::Nk3 / 2 as ::core::ffi::c_int;
    S0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    PA1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
    PA2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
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
    U1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    U2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_12716: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_12800: {
                'port_c_scope_12801: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_13920: {
                            'port_c_scope_13921: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_13925: {
                                        'port_c_scope_13926: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_13930: {
                                                    'port_c_scope_13931: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_14004: {
                                                                'port_c_scope_14005: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_14009: {
                                                                            *(*(*(*(*CGlobals::FR1
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) = 0.0f64;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    'port_c_scope_13932: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_13936: {
                                                                'port_c_scope_13937: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_13941: {
                                                                            *(*(*(*(*CGlobals::FR2
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) = 0.0f64;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                l3 += 1;
                                            }
                                        }
                                    }
                                    l2 += 1;
                                }
                            }
                        }
                        l1 += 1;
                    }
                }
                'port_c_scope_12802: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_13000: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_13007: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_13686: {
                                        'port_c_scope_13687: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::No[spin as usize] {
                                                'port_c_scope_13691: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_13694: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_13739: {
                                                                sum0 += *(*PF1
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                                sum1 += *(*PF1
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    (*PA1.offset(
                                                        (p * CGlobals::No[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .r = sum0;
                                                    (*PA1.offset(
                                                        (p * CGlobals::No[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .i = -sum1;
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                            'port_c_scope_13008: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_13505: {
                                        'port_c_scope_13506: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::Nuo[spin as usize] {
                                                'port_c_scope_13510: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_13513: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_13562: {
                                                                sum0 += *(*PF2
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    ((mu + CGlobals::No
                                                                        [spin as usize])
                                                                        * CGlobals::MatDim
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .r;
                                                                sum1 += *(*PF2
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (p * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * (*D.offset(
                                                                    ((mu + CGlobals::No
                                                                        [spin as usize])
                                                                        * CGlobals::MatDim
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    (*PA2.offset(
                                                        (p * CGlobals::Nuo[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .r = sum0;
                                                    (*PA2.offset(
                                                        (p * CGlobals::Nuo[spin as usize] + mu)
                                                            as isize,
                                                    ))
                                                    .i = -sum1;
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                            Polar_Decompose(CGlobals::No[spin as usize], PA1, U1);
                            Polar_Decompose(CGlobals::Nuo[spin as usize], PA2, U2);
                            m = CGlobals::MatDim;
                            n = CGlobals::No[spin as usize];
                            k = CGlobals::No[spin as usize];
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut m,
                                &raw mut n,
                                &raw mut k,
                                &raw mut alpha,
                                WF.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
                                &raw mut m,
                                U1,
                                &raw mut k,
                                &raw mut beta,
                                PA1,
                                &raw mut m,
                            );
                            m = CGlobals::MatDim;
                            n = CGlobals::Nuo[spin as usize];
                            k = CGlobals::Nuo[spin as usize];
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut m,
                                &raw mut n,
                                &raw mut k,
                                &raw mut alpha,
                                WF.offset(
                                    (*(&raw mut CGlobals::No as *mut ::core::ffi::c_int)
                                        .offset(spin as isize)
                                        * CGlobals::MatDim)
                                        as isize,
                                ) as *mut dcomplex,
                                &raw mut m,
                                U2,
                                &raw mut k,
                                &raw mut beta,
                                PA2,
                                &raw mut m,
                            );
                            'port_c_scope_13019: {
                                l1 = -Ra;
                                while l1 <= Ra {
                                    'port_c_scope_13023: {
                                        'port_c_scope_13024: {
                                            l2 = -Rb;
                                            while l2 <= Rb {
                                                'port_c_scope_13028: {
                                                    'port_c_scope_13029: {
                                                        l3 = -Rc;
                                                        while l3 <= Rc {
                                                            'port_c_scope_13033: {
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_13037: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_13159: {
                                                                            'port_c_scope_13160: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_13164: {
                                                                                        tmp = (*PA1.offset((j * CGlobals::MatDim + i) as isize)).r * co
                                                                                            - (*PA1.offset((j * CGlobals::MatDim + i) as isize)).i * si;
                                                                                        *(*(*(*(*CGlobals::FR1.offset(spin as isize))
                                                                                            .offset((l1 + Ra) as isize))
                                                                                            .offset((l2 + Rb) as isize))
                                                                                            .offset((l3 + Rc) as isize))
                                                                                            .offset((j * CGlobals::MatDim + i) as isize)
                                                                                            += *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double
                                                                                                * tmp;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_13038: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::Nuo
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_13042: {
                                                                            'port_c_scope_13043: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_13047: {
                                                                                        tmp = (*PA2.offset((j * CGlobals::MatDim + i) as isize)).r * co
                                                                                            - (*PA2.offset((j * CGlobals::MatDim + i) as isize)).i * si;
                                                                                        *(*(*(*(*CGlobals::FR2.offset(spin as isize))
                                                                                            .offset((l1 + Ra) as isize))
                                                                                            .offset((l2 + Rb) as isize))
                                                                                            .offset((l3 + Rc) as isize))
                                                                                            .offset((j * CGlobals::MatDim + i) as isize)
                                                                                            += *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double
                                                                                                * tmp;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            l3 += 1;
                                                        }
                                                    }
                                                }
                                                l2 += 1;
                                            }
                                        }
                                    }
                                    l1 += 1;
                                }
                            }
                        }
                        kloop += 1;
                    }
                }
                'port_c_scope_12803: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_12807: {
                            'port_c_scope_12808: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_12812: {
                                        'port_c_scope_12813: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_12817: {
                                                    'port_c_scope_12818: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_12901: {
                                                                'port_c_scope_12902: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_12906: {
                                                                            *(*(*(*(*CGlobals::FR1
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) /= CGlobals::tweight;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    'port_c_scope_12819: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_12823: {
                                                                'port_c_scope_12824: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_12828: {
                                                                            *(*(*(*(*CGlobals::FR2
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(
                                                                                (l1 + Ra) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l2 + Rb) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (l3 + Rc) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (j * CGlobals::MatDim + i)
                                                                                    as isize,
                                                                            ) /= CGlobals::tweight;
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                l3 += 1;
                                            }
                                        }
                                    }
                                    l2 += 1;
                                }
                            }
                        }
                        l1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(S0 as *mut ::core::ffi::c_void);
    free(PA1 as *mut ::core::ffi::c_void);
    free(PA2 as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(U1 as *mut ::core::ffi::c_void);
    free(U2 as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_A11_A12_A21_A22(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut PF1: *mut *mut ::core::ffi::c_double,
    mut PF2: *mut *mut ::core::ffi::c_double,
    mut A11: *mut *mut *mut dcomplex,
    mut A12: *mut *mut *mut dcomplex,
    mut A21: *mut *mut *mut dcomplex,
    mut A22: *mut *mut *mut dcomplex,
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
    let mut p: ::core::ffi::c_int = 0;
    let mut Ra: ::core::ffi::c_int = 0;
    let mut Rb: ::core::ffi::c_int = 0;
    let mut Rc: ::core::ffi::c_int = 0;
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
    let mut tmp2: ::core::ffi::c_double = 0.;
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
    let mut B11: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B22: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Fk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dFk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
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
    Fk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    dFk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_16379: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21118: {
                let fresh14 = &raw mut *dFk.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_16381: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21077: {
                let fresh15 = &raw mut *dHk.offset(i as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_16383: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21036: {
                let fresh16 = &raw mut *dSk.offset(i as isize);
                *fresh16 = malloc(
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
    B22 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t)
            .wrapping_mul(CGlobals::Nuo[spin as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_16386: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_20815: {
                'port_c_scope_20816: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_20820: {
                            'port_c_scope_20821: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_20933: {
                                        *(*(*A11.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_20822: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_20870: {
                                        *(*(*A12.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                        *(*(*A21.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_20823: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Nuo[spin as usize]
                                    * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_20827: {
                                        *(*(*A22.offset(m as isize)).offset(i as isize))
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
    'port_c_scope_16387: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_19022: {
                'port_c_scope_19023: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_19027: {
                            'port_c_scope_19028: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_19032: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_19035: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_19039: {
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
                                                    'port_c_scope_19053: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_19057: {
                                                                'port_c_scope_19058: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_19062: {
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
                                                                                'port_c_scope_19073: {
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sx - 0.0f64 * Rx * s);
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sy - 0.0f64 * Ry * s);
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .r += ctmp2.r * (sz - 0.0f64 * Rz * s);
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sx - 0.0f64 * Rx * s);
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sy - 0.0f64 * Ry * s);
                                                                                    (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                        .i += ctmp2.i * (sz - 0.0f64 * Rz * s);
                                                                                }
                                                                            } else if m < CGlobals::No
                                                                                [spin as usize]
                                                                                && !(n < CGlobals::No
                                                                                    [spin as usize])
                                                                            {
                                                                                'port_c_scope_19076: {
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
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
                                                                                'port_c_scope_19079: {
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sx - Rx * s);
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sy - Ry * s);
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * (sz - Rz * s);
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sx - Rx * s);
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sy - Ry * s);
                                                                                    (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * (sz - Rz * s);
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_19080: {
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * sx;
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * sy;
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .r += ctmp2.r * sz;
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * sx;
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * sy;
                                                                                    (*(*(*A22.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            ((n - CGlobals::No[spin as usize]) * CGlobals::Nuo[spin as usize] + m
                                                                                                - CGlobals::No[spin as usize]) as isize,
                                                                                        ))
                                                                                        .i += ctmp2.i * sz;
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
    'port_c_scope_16389: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_18514: {
                'port_c_scope_18515: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_18762: {
                            lm = CGlobals::No[spin as usize] + m;
                            em = *eval.offset(lm as isize);
                            'port_c_scope_18765: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::No[spin as usize] {
                                    'port_c_scope_18769: {
                                        en = *eval.offset(n as isize);
                                        d = en - em;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + lm) as isize))
                                        .r - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + lm) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + lm) as isize))
                                        .i - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + lm) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::Nuo[spin as usize] + m) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::Nuo[spin as usize] + m) as isize))
                                        .i = ctmp1.r;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                'port_c_scope_18516: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::No[spin as usize] {
                        'port_c_scope_18520: {
                            em = *eval.offset(m as isize);
                            'port_c_scope_18522: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_18526: {
                                        ln = CGlobals::No[spin as usize] + n;
                                        en = *eval.offset(ln as isize);
                                        d = en - em;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((ln * CGlobals::MatDim + m) as isize))
                                        .r - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((ln * CGlobals::MatDim + m) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((ln * CGlobals::MatDim + m) as isize))
                                        .i - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((ln * CGlobals::MatDim + m) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                        .i = ctmp1.r;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            xyz_i += 1;
        }
    }
    'port_c_scope_16390: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_18442: {
                *Fk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *(*dFk.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    Ra = CGlobals::Nk1 / 2 as ::core::ffi::c_int;
    Rb = CGlobals::Nk2 / 2 as ::core::ffi::c_int;
    Rc = CGlobals::Nk3 / 2 as ::core::ffi::c_int;
    'port_c_scope_16394: {
        l1 = -Ra;
        while l1 <= Ra {
            'port_c_scope_17925: {
                'port_c_scope_17926: {
                    l2 = -Rb;
                    while l2 <= Rb {
                        'port_c_scope_17930: {
                            'port_c_scope_17931: {
                                l3 = -Rc;
                                while l3 <= Rc {
                                    'port_c_scope_17935: {
                                        kRn = k1 * l1 as ::core::ffi::c_double
                                            + k2 * l2 as ::core::ffi::c_double
                                            + k3 * l3 as ::core::ffi::c_double;
                                        si = sin(-2.0f64 * PI * kRn);
                                        co = cos(-2.0f64 * PI * kRn);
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
                                        'port_c_scope_17942: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize] {
                                                'port_c_scope_17946: {
                                                    'port_c_scope_17947: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_17951: {
                                                                tmp1 = *(*(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * co;
                                                                tmp2 = *(*(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * si;
                                                                (*Fk.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += tmp1;
                                                                (*Fk.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i += tmp2;
                                                                (*(*dFk.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rx * tmp2;
                                                                (*(*dFk.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rx * tmp1;
                                                                (*(*dFk.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Ry * tmp2;
                                                                (*(*dFk.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Ry * tmp1;
                                                                (*(*dFk.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rz * tmp2;
                                                                (*(*dFk.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rz * tmp1;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    l3 += 1;
                                }
                            }
                        }
                        l2 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    m = CGlobals::MatDim;
    n = CGlobals::No[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Sk,
        &raw mut m,
        WF.offset(0 as ::core::ffi::c_int as isize) as *mut dcomplex,
        &raw mut k,
        &raw mut beta,
        Hk,
        &raw mut m,
    );
    'port_c_scope_16400: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::No[spin as usize] {
            'port_c_scope_17828: {
                *Sk.offset(i as isize) = *Hk.offset(i as isize);
            }
            i += 1;
        }
    }
    m = CGlobals::No[spin as usize];
    n = CGlobals::No[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Fk,
        &raw mut k,
        Sk,
        &raw mut k,
        &raw mut beta,
        B11,
        &raw mut m,
    );
    Calc_Inverse(CGlobals::No[spin as usize], B11);
    'port_c_scope_16406: {
        p = 0 as ::core::ffi::c_int;
        while p < 3 as ::core::ffi::c_int {
            'port_c_scope_17557: {
                m = CGlobals::No[spin as usize];
                n = CGlobals::MatDim;
                k = CGlobals::No[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    B11,
                    &raw mut m,
                    *dFk.offset(p as isize),
                    &raw mut n,
                    &raw mut beta,
                    Hk,
                    &raw mut m,
                );
                m = CGlobals::No[spin as usize];
                n = CGlobals::No[spin as usize];
                k = CGlobals::MatDim;
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    Hk,
                    &raw mut m,
                    Sk,
                    &raw mut k,
                    &raw mut beta,
                    *(*A11.offset(1 as ::core::ffi::c_int as isize)).offset(p as isize),
                    &raw mut m,
                );
                'port_c_scope_17566: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] * CGlobals::No[spin as usize] {
                        'port_c_scope_17570: {
                            ctmp1 = *(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize);
                            (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .r = ctmp1.i;
                            (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .i = -ctmp1.r;
                        }
                        i += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_16407: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_17485: {
                *Fk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *(*dFk.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    Ra = CGlobals::Nk1 / 2 as ::core::ffi::c_int;
    Rb = CGlobals::Nk2 / 2 as ::core::ffi::c_int;
    Rc = CGlobals::Nk3 / 2 as ::core::ffi::c_int;
    'port_c_scope_16411: {
        l1 = -Ra;
        while l1 <= Ra {
            'port_c_scope_16953: {
                'port_c_scope_16954: {
                    l2 = -Rb;
                    while l2 <= Rb {
                        'port_c_scope_16958: {
                            'port_c_scope_16959: {
                                l3 = -Rc;
                                while l3 <= Rc {
                                    'port_c_scope_16963: {
                                        kRn = k1 * l1 as ::core::ffi::c_double
                                            + k2 * l2 as ::core::ffi::c_double
                                            + k3 * l3 as ::core::ffi::c_double;
                                        si = sin(-2.0f64 * PI * kRn);
                                        co = cos(-2.0f64 * PI * kRn);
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
                                        'port_c_scope_16970: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::Nuo[spin as usize] {
                                                'port_c_scope_16974: {
                                                    'port_c_scope_16975: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_16979: {
                                                                tmp1 = *(*(*(*(*CGlobals::FR2
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * co;
                                                                tmp2 = *(*(*(*(*CGlobals::FR2
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * si;
                                                                (*Fk.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += tmp1;
                                                                (*Fk.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i += tmp2;
                                                                (*(*dFk.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rx * tmp2;
                                                                (*(*dFk.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rx * tmp1;
                                                                (*(*dFk.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Ry * tmp2;
                                                                (*(*dFk.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Ry * tmp1;
                                                                (*(*dFk.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rz * tmp2;
                                                                (*(*dFk.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rz * tmp1;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    l3 += 1;
                                }
                            }
                        }
                        l2 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    m = CGlobals::MatDim;
    n = CGlobals::Nuo[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Sk,
        &raw mut m,
        WF.offset(
            (*(&raw mut CGlobals::No as *mut ::core::ffi::c_int).offset(spin as isize)
                * CGlobals::MatDim) as isize,
        ) as *mut dcomplex,
        &raw mut k,
        &raw mut beta,
        Hk,
        &raw mut m,
    );
    'port_c_scope_16417: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::Nuo[spin as usize] {
            'port_c_scope_16848: {
                *Sk.offset(i as isize) = *Hk.offset(i as isize);
            }
            i += 1;
        }
    }
    m = CGlobals::Nuo[spin as usize];
    n = CGlobals::Nuo[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Fk,
        &raw mut k,
        Sk,
        &raw mut k,
        &raw mut beta,
        B22,
        &raw mut m,
    );
    Calc_Inverse(CGlobals::Nuo[spin as usize], B22);
    'port_c_scope_16423: {
        p = 0 as ::core::ffi::c_int;
        while p < 3 as ::core::ffi::c_int {
            'port_c_scope_16561: {
                m = CGlobals::Nuo[spin as usize];
                n = CGlobals::MatDim;
                k = CGlobals::Nuo[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    B22,
                    &raw mut m,
                    *dFk.offset(p as isize),
                    &raw mut n,
                    &raw mut beta,
                    Hk,
                    &raw mut m,
                );
                m = CGlobals::Nuo[spin as usize];
                n = CGlobals::Nuo[spin as usize];
                k = CGlobals::MatDim;
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    Hk,
                    &raw mut m,
                    Sk,
                    &raw mut k,
                    &raw mut beta,
                    *(*A22.offset(1 as ::core::ffi::c_int as isize)).offset(p as isize),
                    &raw mut m,
                );
                'port_c_scope_16570: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Nuo[spin as usize] * CGlobals::Nuo[spin as usize] {
                        'port_c_scope_16574: {
                            ctmp1 = *(*(*A22.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize);
                            (*(*(*A22.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .r = ctmp1.i;
                            (*(*(*A22.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .i = -ctmp1.r;
                        }
                        i += 1;
                    }
                }
            }
            p += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(Fk as *mut ::core::ffi::c_void);
    'port_c_scope_16427: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16518: {
                free(*dFk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dFk as *mut ::core::ffi::c_void);
    'port_c_scope_16429: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16489: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_16431: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16459: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
    free(B11 as *mut ::core::ffi::c_void);
    free(B22 as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Momentum_Matrix(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut P: *mut *mut dcomplex,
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
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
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
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut p0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p2: dcomplex = dcomplex { r: 0., i: 0. };
    'port_c_scope_7517: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_8346: {
                *(*P.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_7518: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_7522: {
                'port_c_scope_7523: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_7527: {
                            'port_c_scope_7528: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_7714: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_7717: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_7721: {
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
                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                        + k2 * l2 as ::core::ffi::c_double
                                                        + k3 * l3 as ::core::ffi::c_double;
                                                    si = sin(2.0f64 * PI * kRn);
                                                    co = cos(2.0f64 * PI * kRn);
                                                    'port_c_scope_7732: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_7736: {
                                                                'port_c_scope_7737: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_7741: {
                                                                            sx = *(*(*(*(*CGlobals::OLPmo
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sy = *(*(*(*(*CGlobals::OLPmo
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sz = *(*(*(*(*CGlobals::OLPmo
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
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
                                                                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sx;
                                                                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sy;
                                                                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sz;
                                                                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sx;
                                                                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sy;
                                                                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sz;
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
                            p0 = *(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            p1 = *(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            p2 = *(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = p0.i;
                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = p1.i;
                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = p2.i;
                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = -p0.r;
                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = -p1.r;
                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = -p2.r;
                        }
                        n += 1;
                    }
                }
            }
            m += 1;
        }
    };
}
pub unsafe extern "C" fn Calc_Momentum_Matrix_CCLee(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut P: *mut *mut dcomplex,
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
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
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
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut p0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p2: dcomplex = dcomplex { r: 0., i: 0. };
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_8431: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_10762: {
                let fresh12 = &raw mut *dHk.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_8433: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_10721: {
                let fresh13 = &raw mut *dSk.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_8434: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_10661: {
                *(*P.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*P.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_8435: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_9798: {
                'port_c_scope_9799: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_9803: {
                            'port_c_scope_9804: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_10023: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_10026: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_10030: {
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
                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                        + k2 * l2 as ::core::ffi::c_double
                                                        + k3 * l3 as ::core::ffi::c_double;
                                                    si = sin(2.0f64 * PI * kRn);
                                                    co = cos(2.0f64 * PI * kRn);
                                                    'port_c_scope_10041: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_10045: {
                                                                'port_c_scope_10046: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_10050: {
                                                                            sx = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sy = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                            sz = *(*(*(*(*(*CGlobals::OLPpo
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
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
                                                                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sx;
                                                                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sy;
                                                                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .r += ctmp2.r * sz;
                                                                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sx;
                                                                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sy;
                                                                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::MatDim + m) as isize))
                                                                                .i += ctmp2.i * sz;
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
                            p0 = *(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            p1 = *(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            p2 = *(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize);
                            d = *eval.offset(m as isize) - *eval.offset(n as isize);
                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = -d * p0.i;
                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = -d * p1.i;
                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .r = -d * p2.i;
                            (*(*P.offset(0 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = d * p0.r;
                            (*(*P.offset(1 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = d * p1.r;
                            (*(*P.offset(2 as ::core::ffi::c_int as isize))
                                .offset((n * CGlobals::MatDim + m) as isize))
                            .i = d * p2.r;
                        }
                        n += 1;
                    }
                }
            }
            m += 1;
        }
    }
    Calc_dHk_dSk(dHk, dSk, WF, spin, k1, k2, k3);
    'port_c_scope_8437: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_8504: {
                'port_c_scope_8505: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::MatDim {
                        'port_c_scope_8509: {
                            em = *eval.offset(m as isize);
                            'port_c_scope_8511: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::MatDim {
                                    'port_c_scope_8515: {
                                        ctmp1.r = (*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + m) as isize))
                                            .r;
                                        ctmp1.i = (*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + m) as isize))
                                            .i;
                                        (*(*P.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize))
                                        .r += ctmp1.r;
                                        (*(*P.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + m) as isize))
                                        .i += ctmp1.i;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            xyz_i += 1;
        }
    }
    'port_c_scope_8438: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8482: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_8440: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8452: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_A12_A21(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut A12: *mut *mut *mut dcomplex,
    mut A21: *mut *mut *mut dcomplex,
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
    let mut dHk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut dSk: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    dHk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_23386: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25558: {
                let fresh18 = &raw mut *dHk.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_23388: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25517: {
                let fresh19 = &raw mut *dSk.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_23389: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_25430: {
                'port_c_scope_25431: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_25435: {
                            'port_c_scope_25436: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_25440: {
                                        *(*(*A12.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                        *(*(*A21.offset(m as isize)).offset(i as isize))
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
    'port_c_scope_23390: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_23971: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_23974: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_23978: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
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
                            'port_c_scope_23992: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_23996: {
                                        'port_c_scope_23997: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_24001: {
                                                    s = *(*(*(*CGlobals::OLP
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    sx = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    sy = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    sz = *(*(*(*(*(*CGlobals::OLPpo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        + *(*CGlobals::Gxyz.offset(GA_AN as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                            * s;
                                                    'port_c_scope_24006: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < CGlobals::No[spin as usize] {
                                                            'port_c_scope_24506: {
                                                                'port_c_scope_24507: {
                                                                    n = CGlobals::No[spin as usize];
                                                                    while n < CGlobals::MatDim {
                                                                        'port_c_scope_24511: {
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
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sx - Rx * s);
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sy - Ry * s);
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sz - Rz * s);
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sx - Rx * s);
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sy - Ry * s);
                                                                            (*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((n - CGlobals::No[spin as usize]) * CGlobals::No[spin as usize] + m) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sz - Rz * s);
                                                                        }
                                                                        n += 1;
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                    'port_c_scope_24007: {
                                                        m = CGlobals::No[spin as usize];
                                                        while m < CGlobals::MatDim {
                                                            'port_c_scope_24011: {
                                                                'port_c_scope_24012: {
                                                                    n = 0 as ::core::ffi::c_int;
                                                                    while n < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_24016: {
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
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sx - Rx * s);
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sy - Ry * s);
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .r += ctmp2.r * (sz - Rz * s);
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sx - Rx * s);
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sy - Ry * s);
                                                                            (*(*(*A21.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    (n * CGlobals::Nuo[spin as usize] + m - CGlobals::No[spin as usize]) as isize,
                                                                                ))
                                                                                .i += ctmp2.i * (sz - Rz * s);
                                                                        }
                                                                        n += 1;
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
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
    Calc_dHk_dSk(dHk, dSk, WF, spin, k1, k2, k3);
    'port_c_scope_23392: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_23459: {
                'port_c_scope_23460: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_23711: {
                            lm = CGlobals::No[spin as usize] + m;
                            em = *eval.offset(lm as isize);
                            'port_c_scope_23714: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::No[spin as usize] {
                                    'port_c_scope_23718: {
                                        en = *eval.offset(n as isize);
                                        d = en - em;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + lm) as isize))
                                        .r - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + lm) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((n * CGlobals::MatDim + lm) as isize))
                                        .i - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((n * CGlobals::MatDim + lm) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::Nuo[spin as usize] + m) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::Nuo[spin as usize] + m) as isize))
                                        .i = ctmp1.r;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
                'port_c_scope_23461: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::No[spin as usize] {
                        'port_c_scope_23465: {
                            em = *eval.offset(m as isize);
                            'port_c_scope_23467: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_23471: {
                                        ln = CGlobals::No[spin as usize] + n;
                                        en = *eval.offset(ln as isize);
                                        d = en - em;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((ln * CGlobals::MatDim + m) as isize))
                                        .r - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((ln * CGlobals::MatDim + m) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((ln * CGlobals::MatDim + m) as isize))
                                        .i - en
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((ln * CGlobals::MatDim + m) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                        .i = ctmp1.r;
                                    }
                                    n += 1;
                                }
                            }
                        }
                        m += 1;
                    }
                }
            }
            xyz_i += 1;
        }
    }
    'port_c_scope_23393: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_23437: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_23395: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_23407: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_A11(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut eval: *mut ::core::ffi::c_double,
    mut PF1: *mut *mut ::core::ffi::c_double,
    mut A11: *mut *mut *mut dcomplex,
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
    let mut p: ::core::ffi::c_int = 0;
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
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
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
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B11: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Fk1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut dFk1: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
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
    Fk1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    dFk1 = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_21233: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_23271: {
                let fresh17 = &raw mut *dFk1.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_21234: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_23199: {
                *Fk1.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *(*dFk1.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk1.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
                *(*dFk1.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                    Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    B11 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t)
            .wrapping_mul(CGlobals::No[spin as usize] as size_t),
    ) as *mut dcomplex;
    'port_c_scope_21236: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_23109: {
                'port_c_scope_23110: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_23114: {
                            'port_c_scope_23115: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_23119: {
                                        *(*(*A11.offset(m as isize)).offset(i as isize))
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
    'port_c_scope_21237: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::No[spin as usize] {
            'port_c_scope_22234: {
                'port_c_scope_22235: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::No[spin as usize] {
                        'port_c_scope_22239: {
                            'port_c_scope_22240: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_22244: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_22247: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_22251: {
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
                                                    'port_c_scope_22265: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_22269: {
                                                                'port_c_scope_22270: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_22274: {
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
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * sx;
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * sy;
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * sz;
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * sx;
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * sy;
                                                                            (*(*(*A11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * sz;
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
    let mut Ra: ::core::ffi::c_int = 0;
    let mut Rb: ::core::ffi::c_int = 0;
    let mut Rc: ::core::ffi::c_int = 0;
    Ra = CGlobals::Nk1 / 2 as ::core::ffi::c_int;
    Rb = CGlobals::Nk2 / 2 as ::core::ffi::c_int;
    Rc = CGlobals::Nk3 / 2 as ::core::ffi::c_int;
    'port_c_scope_21242: {
        l1 = -Ra;
        while l1 <= Ra {
            'port_c_scope_21702: {
                'port_c_scope_21703: {
                    l2 = -Rb;
                    while l2 <= Rb {
                        'port_c_scope_21707: {
                            'port_c_scope_21708: {
                                l3 = -Rc;
                                while l3 <= Rc {
                                    'port_c_scope_21712: {
                                        kRn = k1 * l1 as ::core::ffi::c_double
                                            + k2 * l2 as ::core::ffi::c_double
                                            + k3 * l3 as ::core::ffi::c_double;
                                        si = sin(-2.0f64 * PI * kRn);
                                        co = cos(-2.0f64 * PI * kRn);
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
                                        'port_c_scope_21719: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize] {
                                                'port_c_scope_21723: {
                                                    'port_c_scope_21724: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_21728: {
                                                                tmp1 = *(*(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * co;
                                                                tmp2 = *(*(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset((l1 + Ra) as isize))
                                                                .offset((l2 + Rb) as isize))
                                                                .offset((l3 + Rc) as isize))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ) * si;
                                                                (*Fk1.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += tmp1;
                                                                (*Fk1.offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i += tmp2;
                                                                (*(*dFk1.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rx * tmp2;
                                                                (*(*dFk1.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rx * tmp1;
                                                                (*(*dFk1.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Ry * tmp2;
                                                                (*(*dFk1.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Ry * tmp1;
                                                                (*(*dFk1.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r += Rz * tmp2;
                                                                (*(*dFk1.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i -= Rz * tmp1;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    l3 += 1;
                                }
                            }
                        }
                        l2 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    m = CGlobals::MatDim;
    n = CGlobals::No[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Sk,
        &raw mut m,
        WF,
        &raw mut k,
        &raw mut beta,
        Hk,
        &raw mut m,
    );
    'port_c_scope_21248: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::No[spin as usize] {
            'port_c_scope_21608: {
                *Sk.offset(i as isize) = *Hk.offset(i as isize);
            }
            i += 1;
        }
    }
    m = CGlobals::No[spin as usize];
    n = CGlobals::No[spin as usize];
    k = CGlobals::MatDim;
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut alpha,
        Fk1,
        &raw mut k,
        Sk,
        &raw mut k,
        &raw mut beta,
        B11,
        &raw mut m,
    );
    Calc_Inverse(CGlobals::No[spin as usize], B11);
    'port_c_scope_21254: {
        p = 0 as ::core::ffi::c_int;
        while p < 3 as ::core::ffi::c_int {
            'port_c_scope_21322: {
                m = CGlobals::No[spin as usize];
                n = CGlobals::MatDim;
                k = CGlobals::No[spin as usize];
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    B11,
                    &raw mut m,
                    *dFk1.offset(p as isize),
                    &raw mut n,
                    &raw mut beta,
                    Hk,
                    &raw mut m,
                );
                m = CGlobals::No[spin as usize];
                n = CGlobals::No[spin as usize];
                k = CGlobals::MatDim;
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut m,
                    &raw mut n,
                    &raw mut k,
                    &raw mut alpha,
                    Hk,
                    &raw mut m,
                    Sk,
                    &raw mut k,
                    &raw mut beta,
                    *(*A11.offset(1 as ::core::ffi::c_int as isize)).offset(p as isize),
                    &raw mut m,
                );
                'port_c_scope_21331: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] * CGlobals::No[spin as usize] {
                        'port_c_scope_21335: {
                            ctmp1 = *(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize);
                            (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .r = ctmp1.i;
                            (*(*(*A11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .i = -ctmp1.r;
                        }
                        i += 1;
                    }
                }
            }
            p += 1;
        }
    }
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(Fk1 as *mut ::core::ffi::c_void);
    'port_c_scope_21258: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21278: {
                free(*dFk1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dFk1 as *mut ::core::ffi::c_void);
    free(B11 as *mut ::core::ffi::c_void);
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
pub unsafe extern "C" fn Polar_Decompose(
    mut n: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut U: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut rwork: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sv: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut W: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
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
    work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
        as *mut dcomplex;
    rwork = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(lwork as size_t),
    ) as *mut ::core::ffi::c_double;
    W = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    VT = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    zgesvd_(
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        A,
        &raw mut n,
        sv,
        W,
        &raw mut n,
        VT,
        &raw mut n,
        work,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    M = n;
    N = n;
    K = n;
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut M,
        &raw mut N,
        &raw mut K,
        &raw mut alpha,
        W,
        &raw mut M,
        VT,
        &raw mut K,
        &raw mut beta,
        U,
        &raw mut M,
    );
    free(sv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    free(rwork as *mut ::core::ffi::c_void);
    free(W as *mut ::core::ffi::c_void);
    free(VT as *mut ::core::ffi::c_void);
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
    'port_c_scope_15998: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_16155: {
                'port_c_scope_16156: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_16160: {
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
    'port_c_scope_16003: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_16047: {
                'port_c_scope_16048: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_16052: {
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
pub unsafe extern "C" fn Calc_Guiding_Functions_1(mut PF1: *mut *mut ::core::ffi::c_double) {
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
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut S0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut J1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    S0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    J1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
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
    'port_c_scope_14300: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14360: {
                'port_c_scope_14361: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14932: {
                            *J1.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_14362: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_14691: {
                            p1 = *CGlobals::TK2i.offset(kloop as isize);
                            p2 = *CGlobals::TK2j.offset(kloop as isize);
                            p3 = *CGlobals::TK2k.offset(kloop as isize);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_14701: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_14705: {
                                        'port_c_scope_14706: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_14710: {
                                                    'port_c_scope_14711: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_14715: {
                                                                tmp = (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .r + (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                                *J1.offset(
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
                'port_c_scope_14363: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14667: {
                            *J1.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                Calc_S0(spin, k1, k2, k3, S0);
                lapack_dsygvx(
                    CGlobals::MatDim,
                    1 as ::core::ffi::c_int,
                    CGlobals::No[spin as usize],
                    J1,
                    S0,
                    *PF1.offset(spin as isize),
                    eval,
                );
                'port_c_scope_14366: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] {
                        'port_c_scope_14370: {
                            printf(
                                b"J1 %i %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                *eval.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(S0 as *mut ::core::ffi::c_void);
    free(J1 as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_Guiding_Functions_1_2(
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
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut S0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut J1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut J2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Sk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    S0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    J1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    J2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut ::core::ffi::c_double;
    D = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t)
            .wrapping_mul(CGlobals::MatDim as size_t),
    ) as *mut dcomplex;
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
    'port_c_scope_15086: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_15154: {
                'port_c_scope_15155: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_15727: {
                            *J1.offset(i as isize) = 0.0f64;
                            *J2.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15156: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_15361: {
                            p1 = *CGlobals::TK2i.offset(kloop as isize);
                            p2 = *CGlobals::TK2j.offset(kloop as isize);
                            p3 = *CGlobals::TK2k.offset(kloop as isize);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_15371: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_15504: {
                                        'port_c_scope_15505: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_15509: {
                                                    'port_c_scope_15510: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_15514: {
                                                                tmp = (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .r + (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                                *J1.offset(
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
                            'port_c_scope_15372: {
                                mu = CGlobals::No[spin as usize];
                                while mu < CGlobals::MatDim {
                                    'port_c_scope_15376: {
                                        'port_c_scope_15377: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_15381: {
                                                    'port_c_scope_15382: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_15386: {
                                                                tmp = (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .r * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .r + (*D.offset(
                                                                    (mu * CGlobals::MatDim + i)
                                                                        as isize,
                                                                ))
                                                                .i * (*D.offset(
                                                                    (mu * CGlobals::MatDim + j)
                                                                        as isize,
                                                                ))
                                                                .i;
                                                                *J2.offset(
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
                'port_c_scope_15157: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_15337: {
                            *J1.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15158: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_15313: {
                            *J2.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                Calc_S0(spin, k1, k2, k3, S0);
                lapack_dsygvx(
                    CGlobals::MatDim,
                    1 as ::core::ffi::c_int,
                    CGlobals::No[spin as usize],
                    J1,
                    S0,
                    *PF1.offset(spin as isize),
                    eval,
                );
                'port_c_scope_15161: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] {
                        'port_c_scope_15246: {
                            printf(
                                b"J1 %i %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                *eval.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                Calc_S0(spin, k1, k2, k3, S0);
                lapack_dsygvx(
                    CGlobals::MatDim,
                    1 as ::core::ffi::c_int,
                    CGlobals::Nuo[spin as usize],
                    J2,
                    S0,
                    *PF2.offset(spin as isize),
                    eval,
                );
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                'port_c_scope_15165: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_15169: {
                            printf(
                                b"J2 %i %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                *eval.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(S0 as *mut ::core::ffi::c_void);
    free(J1 as *mut ::core::ffi::c_void);
    free(J2 as *mut ::core::ffi::c_void);
    free(D as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    free(Sk as *mut ::core::ffi::c_void);
    free(WF as *mut ::core::ffi::c_void);
    free(eval as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Calc_D(
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut WF: *mut dcomplex,
    mut D: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_int = 0;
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
    let mut s0: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    'port_c_scope_11525: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_11912: {
                *D.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_11526: {
        mu = 0 as ::core::ffi::c_int;
        while mu < CGlobals::MatDim {
            'port_c_scope_11530: {
                'port_c_scope_11531: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= CGlobals::atomnum {
                        'port_c_scope_11535: {
                            tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                            Anum = *CGlobals::MP.offset(GA_AN as isize);
                            'port_c_scope_11538: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_11542: {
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
                                        Bnum = *CGlobals::MP.offset(GB_AN as isize);
                                        'port_c_scope_11553: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_11557: {
                                                    'port_c_scope_11558: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_11562: {
                                                                s = *(*(*(*CGlobals::OLP
                                                                    .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                s0 = s * co;
                                                                s1 = s * si;
                                                                (*D.offset(
                                                                    (mu * CGlobals::MatDim
                                                                        + Anum
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .r += (*WF.offset(
                                                                    (mu * CGlobals::MatDim
                                                                        + Bnum
                                                                        + j)
                                                                        as isize,
                                                                ))
                                                                .r * s0
                                                                    - (*WF.offset(
                                                                        (mu * CGlobals::MatDim
                                                                            + Bnum
                                                                            + j)
                                                                            as isize,
                                                                    ))
                                                                    .i * s1;
                                                                (*D.offset(
                                                                    (mu * CGlobals::MatDim
                                                                        + Anum
                                                                        + i)
                                                                        as isize,
                                                                ))
                                                                .i += (*WF.offset(
                                                                    (mu * CGlobals::MatDim
                                                                        + Bnum
                                                                        + j)
                                                                        as isize,
                                                                ))
                                                                .r * s1
                                                                    + (*WF.offset(
                                                                        (mu * CGlobals::MatDim
                                                                            + Bnum
                                                                            + j)
                                                                            as isize,
                                                                    ))
                                                                    .i * s0;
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
            mu += 1;
        }
    };
}
pub unsafe extern "C" fn Calc_S0(
    mut spin: ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut S0: *mut ::core::ffi::c_double,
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
    'port_c_scope_14454: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_14636: {
                *S0.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_14455: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_14459: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_14462: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_14466: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            if Rn == 0 as ::core::ffi::c_int {
                                'port_c_scope_14473: {
                                    'port_c_scope_14474: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_14478: {
                                                'port_c_scope_14479: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_14483: {
                                                            s = *(*(*(*CGlobals::OLP
                                                                .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            *S0.offset(
                                                                ((Bnum + j) * CGlobals::MatDim
                                                                    + Anum
                                                                    + i)
                                                                    as isize,
                                                            ) = s;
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
    };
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
    'port_c_scope_11979: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_12352: {
                *Hk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Sk.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_11980: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_11984: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_11987: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_11991: {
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
                            'port_c_scope_12002: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_12006: {
                                        'port_c_scope_12007: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_12011: {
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
    'port_c_scope_8714: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_9674: {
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
    'port_c_scope_8715: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_8894: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_8897: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_8901: {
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
                            'port_c_scope_8915: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_8919: {
                                        'port_c_scope_8920: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_8924: {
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
    'port_c_scope_8716: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8728: {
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
pub unsafe extern "C" fn lapack_dsygvx(
    mut N: ::core::ffi::c_int,
    mut IL: ::core::ffi::c_int,
    mut IU: ::core::ffi::c_int,
    mut A: *mut ::core::ffi::c_double,
    mut B: *mut ::core::ffi::c_double,
    mut Z: *mut ::core::ffi::c_double,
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
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut M: ::core::ffi::c_int = 0;
    let mut INFO: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    ITYPE = 1 as ::core::ffi::c_int;
    LDA = N;
    LDB = N;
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
    dsygvx_(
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
        IWORK,
        IFAIL,
        &raw mut INFO,
    );
    free(WORK as *mut ::core::ffi::c_void);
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
    'port_c_scope_6131: {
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
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    if strcasecmp(
        mode,
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4827: {
            CGlobals::MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::MatDim = 0 as ::core::ffi::c_int;
            'port_c_scope_5281: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_5888: {
                        *CGlobals::MP.offset(GA_AN as isize) = CGlobals::MatDim;
                        CGlobals::MatDim += *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                    }
                    GA_AN += 1;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_5758: {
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
                'port_c_scope_5759: {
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
                'port_c_scope_5729: {
                    CGlobals::Nomax = CGlobals::No[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_5730: {
                    CGlobals::Nomax = CGlobals::No[0 as ::core::ffi::c_int as usize];
                }
            }
            if CGlobals::Nuo[0 as ::core::ffi::c_int as usize]
                < CGlobals::Nuo[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_5700: {
                    CGlobals::Nuomax = CGlobals::Nuo[1 as ::core::ffi::c_int as usize];
                }
            } else {
                'port_c_scope_5701: {
                    CGlobals::Nuomax = CGlobals::Nuo[0 as ::core::ffi::c_int as usize];
                }
            }
            CGlobals::PF1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_5286: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5656: {
                        let fresh2 = &raw mut *CGlobals::PF1.offset(spin as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::MatDim as size_t)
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
            'port_c_scope_5288: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5610: {
                        let fresh3 = &raw mut *CGlobals::PF2.offset(spin as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::MatDim as size_t)
                                .wrapping_mul(CGlobals::MatDim as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    spin += 1;
                }
            }
            CGlobals::FR1 = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_5290: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5453: {
                        let fresh4 = &raw mut *CGlobals::FR1.offset(spin as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(CGlobals::Nk1 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_5455: {
                            l1 = 0 as ::core::ffi::c_int;
                            while l1 < CGlobals::Nk1 {
                                'port_c_scope_5459: {
                                    let fresh5 = &raw mut *(*CGlobals::FR1.offset(spin as isize))
                                        .offset(l1 as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::Nk2 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_5461: {
                                        l2 = 0 as ::core::ffi::c_int;
                                        while l2 < CGlobals::Nk2 {
                                            'port_c_scope_5465: {
                                                let fresh6 = &raw mut *(*(*CGlobals::FR1
                                                    .offset(spin as isize))
                                                .offset(l1 as isize))
                                                .offset(l2 as isize);
                                                *fresh6 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(CGlobals::Nk3 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_5467: {
                                                    l3 = 0 as ::core::ffi::c_int;
                                                    while l3 < CGlobals::Nk3 {
                                                        'port_c_scope_5471: {
                                                            let fresh7 =
                                                                &raw mut *(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset(l1 as isize))
                                                                .offset(l2 as isize))
                                                                .offset(l3 as isize);
                                                            *fresh7 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        CGlobals::MatDim as size_t,
                                                                    )
                                                                    .wrapping_mul(
                                                                        CGlobals::Nomax as size_t,
                                                                    ),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                        }
                                                        l3 += 1;
                                                    }
                                                }
                                            }
                                            l2 += 1;
                                        }
                                    }
                                }
                                l1 += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            CGlobals::FR2 = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_5292: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5296: {
                        let fresh8 = &raw mut *CGlobals::FR2.offset(spin as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(CGlobals::Nk1 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_5298: {
                            l1 = 0 as ::core::ffi::c_int;
                            while l1 < CGlobals::Nk1 {
                                'port_c_scope_5302: {
                                    let fresh9 = &raw mut *(*CGlobals::FR2.offset(spin as isize))
                                        .offset(l1 as isize);
                                    *fresh9 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::Nk2 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_5304: {
                                        l2 = 0 as ::core::ffi::c_int;
                                        while l2 < CGlobals::Nk2 {
                                            'port_c_scope_5308: {
                                                let fresh10 = &raw mut *(*(*CGlobals::FR2
                                                    .offset(spin as isize))
                                                .offset(l1 as isize))
                                                .offset(l2 as isize);
                                                *fresh10 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(CGlobals::Nk3 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_5310: {
                                                    l3 = 0 as ::core::ffi::c_int;
                                                    while l3 < CGlobals::Nk3 {
                                                        'port_c_scope_5314: {
                                                            let fresh11 =
                                                                &raw mut *(*(*(*CGlobals::FR2
                                                                    .offset(spin as isize))
                                                                .offset(l1 as isize))
                                                                .offset(l2 as isize))
                                                                .offset(l3 as isize);
                                                            *fresh11 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        CGlobals::MatDim as size_t,
                                                                    )
                                                                    .wrapping_mul(
                                                                        CGlobals::Nuomax as size_t,
                                                                    ),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                        }
                                                        l3 += 1;
                                                    }
                                                }
                                            }
                                            l2 += 1;
                                        }
                                    }
                                }
                                l1 += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    } else if strcasecmp(mode, b"free\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4830: {
            free(CGlobals::MP as *mut ::core::ffi::c_void);
            'port_c_scope_4832: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5242: {
                        free(*CGlobals::PF1.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::PF1 as *mut ::core::ffi::c_void);
            'port_c_scope_4834: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_5213: {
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
            'port_c_scope_4843: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Nk1 {
                    'port_c_scope_5112: {
                        'port_c_scope_5113: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Nk2 {
                                'port_c_scope_5129: {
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
            'port_c_scope_4845: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_4987: {
                        'port_c_scope_4988: {
                            l1 = 0 as ::core::ffi::c_int;
                            while l1 < CGlobals::Nk1 {
                                'port_c_scope_5003: {
                                    'port_c_scope_5004: {
                                        l2 = 0 as ::core::ffi::c_int;
                                        while l2 < CGlobals::Nk2 {
                                            'port_c_scope_5023: {
                                                'port_c_scope_5024: {
                                                    l3 = 0 as ::core::ffi::c_int;
                                                    while l3 < CGlobals::Nk3 {
                                                        'port_c_scope_5047: {
                                                            free(
                                                                *(*(*(*CGlobals::FR1
                                                                    .offset(spin as isize))
                                                                .offset(l1 as isize))
                                                                .offset(l2 as isize))
                                                                .offset(l3 as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l3 += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::FR1.offset(spin as isize))
                                                        .offset(l1 as isize))
                                                    .offset(l2 as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            l2 += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::FR1.offset(spin as isize)).offset(l1 as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l1 += 1;
                            }
                        }
                        free(*CGlobals::FR1.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::FR1 as *mut ::core::ffi::c_void);
            'port_c_scope_4847: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_4858: {
                        'port_c_scope_4859: {
                            l1 = 0 as ::core::ffi::c_int;
                            while l1 < CGlobals::Nk1 {
                                'port_c_scope_4875: {
                                    'port_c_scope_4876: {
                                        l2 = 0 as ::core::ffi::c_int;
                                        while l2 < CGlobals::Nk2 {
                                            'port_c_scope_4896: {
                                                'port_c_scope_4897: {
                                                    l3 = 0 as ::core::ffi::c_int;
                                                    while l3 < CGlobals::Nk3 {
                                                        'port_c_scope_4921: {
                                                            free(
                                                                *(*(*(*CGlobals::FR2
                                                                    .offset(spin as isize))
                                                                .offset(l1 as isize))
                                                                .offset(l2 as isize))
                                                                .offset(l3 as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l3 += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::FR2.offset(spin as isize))
                                                        .offset(l1 as isize))
                                                    .offset(l2 as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            l2 += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::FR2.offset(spin as isize)).offset(l1 as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l1 += 1;
                            }
                        }
                        free(*CGlobals::FR2.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::FR2 as *mut ::core::ffi::c_void);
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
pub unsafe extern "C" fn Set_Kpoints() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    CGlobals::k_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Nk1 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_3929: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_4622: {
                let fresh0 = &raw mut *CGlobals::k_op.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::Nk2 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_4624: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_4628: {
                            let fresh1 =
                                &raw mut *(*CGlobals::k_op.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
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
    'port_c_scope_3930: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_4567: {
                'port_c_scope_4568: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_4572: {
                            'port_c_scope_4573: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_4577: {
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
    'port_c_scope_3931: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_4292: {
                'port_c_scope_4293: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_4297: {
                            'port_c_scope_4298: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_4302: {
                                        if *(*(*CGlobals::k_op.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize)
                                            == -(999 as ::core::ffi::c_int)
                                        {
                                            'port_c_scope_4305: {
                                                if i == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * i == CGlobals::Nk1
                                                {
                                                    'port_c_scope_4498: {
                                                        ii = i;
                                                    }
                                                } else {
                                                    'port_c_scope_4499: {
                                                        ii = CGlobals::Nk1 - i;
                                                    }
                                                }
                                                if j == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * j == CGlobals::Nk2
                                                {
                                                    'port_c_scope_4471: {
                                                        ij = j;
                                                    }
                                                } else {
                                                    'port_c_scope_4472: {
                                                        ij = CGlobals::Nk2 - j;
                                                    }
                                                }
                                                if k == 0 as ::core::ffi::c_int
                                                    || 2 as ::core::ffi::c_int * k == CGlobals::Nk3
                                                {
                                                    'port_c_scope_4444: {
                                                        ik = k;
                                                    }
                                                } else {
                                                    'port_c_scope_4445: {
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
                                                    'port_c_scope_4311: {
                                                        *(*(*CGlobals::k_op.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize) =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_4312: {
                                                        if CGlobals::job_id
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_4315: {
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
                                                        } else {
                                                            'port_c_scope_4316: {
                                                                *(*(*CGlobals::k_op
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) =
                                                                    2 as ::core::ffi::c_int;
                                                                *(*(*CGlobals::k_op
                                                                    .offset(ii as isize))
                                                                .offset(ij as isize))
                                                                .offset(ik as isize) =
                                                                    0 as ::core::ffi::c_int;
                                                            }
                                                        }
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
    'port_c_scope_3933: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_4230: {
                'port_c_scope_4231: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_4235: {
                            'port_c_scope_4236: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_4240: {
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*CGlobals::k_op.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                        {
                                            'port_c_scope_4243: {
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
    'port_c_scope_3942: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nk1 {
            'port_c_scope_3974: {
                k1 = i as ::core::ffi::c_double / CGlobals::Nk1 as ::core::ffi::c_double;
                'port_c_scope_3976: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nk2 {
                        'port_c_scope_3980: {
                            k2 =
                                j as ::core::ffi::c_double / CGlobals::Nk2 as ::core::ffi::c_double;
                            'port_c_scope_3982: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::Nk3 {
                                    'port_c_scope_3986: {
                                        k3 = k as ::core::ffi::c_double
                                            / CGlobals::Nk3 as ::core::ffi::c_double;
                                        if (0 as ::core::ffi::c_int)
                                            < *(*(*CGlobals::k_op.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                        {
                                            'port_c_scope_3990: {
                                                *CGlobals::T_KGrids1
                                                    .offset(CGlobals::T_knum as isize) = k1;
                                                *CGlobals::T_KGrids2
                                                    .offset(CGlobals::T_knum as isize) = k2;
                                                *CGlobals::T_KGrids3
                                                    .offset(CGlobals::T_knum as isize) = k3;
                                                *CGlobals::T_k_op
                                                    .offset(CGlobals::T_knum as isize) =
                                                    *(*(*CGlobals::k_op.offset(i as isize))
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
    'port_c_scope_3944: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < CGlobals::T_knum {
            'port_c_scope_3948: {
                CGlobals::tweight +=
                    *CGlobals::T_k_op.offset(kloop as isize) as ::core::ffi::c_double;
            }
            kloop += 1;
        }
    };
}
pub unsafe extern "C" fn Cdiv(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    let mut r: ::core::ffi::c_double = 0.;
    let mut den: ::core::ffi::c_double = 0.;
    if fabs(b.r) >= fabs(b.i) {
        'port_c_scope_3460: {
            r = b.i / b.r;
            den = b.r + r * b.i;
            c.r = (a.r + r * a.i) / den;
            c.i = (a.i - r * a.r) / den;
        }
    } else {
        'port_c_scope_3461: {
            r = b.r / b.i;
            den = b.i + r * b.r;
            c.r = (a.r * r + a.i) / den;
            c.i = (a.i * r - a.r) / den;
        }
    }
    return c;
}
pub unsafe extern "C" fn Cmul(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r * b.r - a.i * b.i;
    c.i = a.i * b.r + a.r * b.i;
    return c;
}
pub unsafe extern "C" fn Cadd(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r + b.r;
    c.i = a.i + b.i;
    return c;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    pub static mut job_id: ::core::ffi::c_int = 0;
    pub static mut Nk3: ::core::ffi::c_int = 0;
    pub static mut Nk1: ::core::ffi::c_int = 0;
    pub static mut MatDim: ::core::ffi::c_int = 0;
    pub static mut Nk2: ::core::ffi::c_int = 0;
    pub static mut T_knum: ::core::ffi::c_int = 0;
    pub static mut No: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut MP: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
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
    pub static mut k_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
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
    pub static mut FR1: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut FR2: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
