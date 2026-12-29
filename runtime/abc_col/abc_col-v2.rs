// Original source: source/abc_col-v2.c.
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
    CGlobals::job_id = 6 as ::core::ffi::c_int;
    CGlobals::Nk1 = 5 as ::core::ffi::c_int;
    CGlobals::Nk2 = 1 as ::core::ffi::c_int;
    CGlobals::Nk3 = 1 as ::core::ffi::c_int;
    read_scfout(argv);
    allocate_free_arrays(
        b"allocate\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    Set_Kpoints();
    if CGlobals::job_id == 1 as ::core::ffi::c_int {
        Chern_Number();
    } else if CGlobals::job_id == 2 as ::core::ffi::c_int {
        Dispersion_Berry_Connections();
    } else if CGlobals::job_id == 4 as ::core::ffi::c_int {
        Polarization();
    } else if CGlobals::job_id == 5 as ::core::ffi::c_int {
        Linear_Opt_Conductivity();
    } else if CGlobals::job_id == 6 as ::core::ffi::c_int {
        Linear_Opt_Conductivity_Berry_Connection();
    } else if CGlobals::job_id == 7 as ::core::ffi::c_int {
        SHG();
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
    'port_c_scope_32271: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_33832: {
                let fresh37 = &raw mut *A11.offset(m as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_33834: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33838: {
                            let fresh38 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh38 = malloc(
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
    'port_c_scope_32273: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_33760: {
                let fresh39 = &raw mut *A12.offset(m as isize);
                *fresh39 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_33762: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33766: {
                            let fresh40 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh40 = malloc(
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
    'port_c_scope_32275: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_33688: {
                let fresh41 = &raw mut *A21.offset(m as isize);
                *fresh41 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_33690: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33694: {
                            let fresh42 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh42 = malloc(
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
    'port_c_scope_32277: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_33616: {
                let fresh43 = &raw mut *A22.offset(m as isize);
                *fresh43 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_33618: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_33622: {
                            let fresh44 = &raw mut *(*A22.offset(m as isize)).offset(i as isize);
                            *fresh44 = malloc(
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
    'port_c_scope_32279: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_33558: {
                'port_c_scope_33559: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int {
                        'port_c_scope_33563: {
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
    'port_c_scope_32280: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33138: {
                'port_c_scope_33139: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_33143: {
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
                            'port_c_scope_33151: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_33386: {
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
                            'port_c_scope_33158: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_33226: {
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
                        }
                        kloop += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
    'port_c_scope_32283: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_32999: {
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
    'port_c_scope_32284: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_32640: {
                'port_c_scope_32641: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_32881: {
                            tmp = (Pol2[spin as usize][0 as ::core::ffi::c_int as usize]
                                * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][1 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][2 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            while tmp < 0.0f64 {
                                'port_c_scope_32906: {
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
        'port_c_scope_32529: {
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
    'port_c_scope_32286: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32482: {
                'port_c_scope_32483: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32498: {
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
    'port_c_scope_32288: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32426: {
                'port_c_scope_32427: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32442: {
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
    'port_c_scope_32290: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32370: {
                'port_c_scope_32371: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32386: {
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
    'port_c_scope_32292: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32312: {
                'port_c_scope_32313: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32329: {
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
pub unsafe extern "C" fn Linear_Opt_Conductivity_Berry_Connection() {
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
    eta = 0.02f64 / eV2Hartree;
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
    'port_c_scope_30296: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32105: {
                let fresh31 = &raw mut *A12.offset(m as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_32107: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32111: {
                            let fresh32 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh32 = malloc(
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
    'port_c_scope_30298: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_32033: {
                let fresh33 = &raw mut *A21.offset(m as isize);
                *fresh33 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_32035: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_32039: {
                            let fresh34 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh34 = malloc(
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
    'port_c_scope_30301: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_31952: {
                let fresh35 = &raw mut *sigma.offset(i as isize);
                *fresh35 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ng as size_t),
                ) as *mut dcomplex;
                'port_c_scope_31954: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng {
                        'port_c_scope_31958: {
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
    spin = 0 as ::core::ffi::c_int;
    kloop = 2 as ::core::ffi::c_int;
    k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
    k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
    k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
    Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
    lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
    Calc_A12_A21(spin, k1, k2, k3, WF, eval, A12, A21);
    let mut P: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    P = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_30314: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_31803: {
                let fresh36 = &raw mut *P.offset(i as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    Calc_Momentum_Matrix(spin, k1, k2, k3, WF, eval, P);
    printf(b"A12.r\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_30317: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_31666: {
                'port_c_scope_31667: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_31677: {
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                (*eval.offset(j as isize)
                                    - *eval.offset((i + CGlobals::No[spin as usize]) as isize))
                                    * ((*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                    .r + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                    .r),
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
    'port_c_scope_30319: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_31546: {
                'port_c_scope_31547: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_31557: {
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                (*eval.offset(j as isize)
                                    - *eval.offset((i + CGlobals::No[spin as usize]) as isize))
                                    * ((*(*(*A12.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                    .i + (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((j * CGlobals::No[spin as usize] + i) as isize))
                                    .i),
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
    printf(b"P12.r\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_30321: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_31472: {
                'port_c_scope_31473: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_31483: {
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                (*(*P.offset(0 as ::core::ffi::c_int as isize)).offset(
                                    ((j + CGlobals::No[spin as usize]) * CGlobals::MatDim + i)
                                        as isize,
                                ))
                                .r,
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
    printf(b"P12.i\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_30323: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_31396: {
                'port_c_scope_31397: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_31407: {
                            printf(
                                b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                (*(*P.offset(0 as ::core::ffi::c_int as isize)).offset(
                                    ((j + CGlobals::No[spin as usize]) * CGlobals::MatDim + i)
                                        as isize,
                                ))
                                .i,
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
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
    'port_c_scope_30326: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_30577: {
                'port_c_scope_30578: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_30699: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A12_A21(spin, k1, k2, k3, WF, eval, A12, A21);
                            'port_c_scope_30706: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_31146: {
                                        'port_c_scope_31147: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize]
                                                * CGlobals::Nuo[spin as usize]
                                            {
                                                'port_c_scope_31151: {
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
                            'port_c_scope_30707: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_30711: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_30713: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 3 as ::core::ffi::c_int {
                                                'port_c_scope_30717: {
                                                    'port_c_scope_30718: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_30722: {
                                                                csum = Complex(0.0f64, 0.0f64);
                                                                'port_c_scope_30724: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_30786: {
                                                                            em = *eval
                                                                                .offset(m as isize);
                                                                            'port_c_scope_30788: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < CGlobals::Nuo
                                                                                    [spin as usize]
                                                                                {
                                                                                    'port_c_scope_30792: {
                                                                                        en = *eval.offset(n as isize);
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
                'port_c_scope_30580: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30584: {
                            'port_c_scope_30585: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_30589: {
                                        'port_c_scope_30590: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < Ng {
                                                'port_c_scope_30594: {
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
    'port_c_scope_30327: {
        p = 0 as ::core::ffi::c_int;
        while p < Ng {
            'port_c_scope_30520: {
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
    'port_c_scope_30332: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_30443: {
                'port_c_scope_30444: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30459: {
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
    'port_c_scope_30334: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_30386: {
                'port_c_scope_30387: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_30403: {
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
    'port_c_scope_30337: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_30349: {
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
    'port_c_scope_29162: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_30147: {
                let fresh29 = &raw mut *P.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    sigma = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(9 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_29164: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_30081: {
                let fresh30 = &raw mut *sigma.offset(i as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ng as size_t),
                ) as *mut dcomplex;
                'port_c_scope_30083: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng {
                        'port_c_scope_30087: {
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
    'port_c_scope_29167: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_29325: {
                'port_c_scope_29326: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_29448: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_Momentum_Matrix(spin, k1, k2, k3, WF, eval, P);
                            'port_c_scope_29455: {
                                p = 0 as ::core::ffi::c_int;
                                while p < Ng {
                                    'port_c_scope_29459: {
                                        omega = omega_min + p as ::core::ffi::c_double * domega;
                                        'port_c_scope_29461: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 3 as ::core::ffi::c_int {
                                                'port_c_scope_29465: {
                                                    'port_c_scope_29466: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_29470: {
                                                                csum = Complex(0.0f64, 0.0f64);
                                                                'port_c_scope_29472: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < CGlobals::MatDim {
                                                                        'port_c_scope_29534: {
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
                                                                            'port_c_scope_29540: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < CGlobals::MatDim {
                                                                                    'port_c_scope_29544: {
                                                                                        if m != n {
                                                                                            'port_c_scope_29547: {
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
                'port_c_scope_29328: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_29332: {
                            'port_c_scope_29333: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_29337: {
                                        'port_c_scope_29338: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < Ng {
                                                'port_c_scope_29342: {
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
    'port_c_scope_29168: {
        p = 0 as ::core::ffi::c_int;
        while p < Ng {
            'port_c_scope_29267: {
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
    'port_c_scope_29173: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_29217: {
                free(*P.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(P as *mut ::core::ffi::c_void);
    'port_c_scope_29175: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_29187: {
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
    'port_c_scope_28136: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_29018: {
                let fresh25 = &raw mut *A12.offset(m as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_29020: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_29024: {
                            let fresh26 = &raw mut *(*A12.offset(m as isize)).offset(i as isize);
                            *fresh26 = malloc(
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
    'port_c_scope_28138: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28946: {
                let fresh27 = &raw mut *A21.offset(m as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28948: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28952: {
                            let fresh28 = &raw mut *(*A21.offset(m as isize)).offset(i as isize);
                            *fresh28 = malloc(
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
    'port_c_scope_28140: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_28863: {
                'port_c_scope_28864: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28868: {
                            'port_c_scope_28869: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_28873: {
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
    'port_c_scope_28141: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_28421: {
                'port_c_scope_28422: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_28426: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_A12_A21(spin, k1, k2, k3, WF, eval, A12, A21);
                            'port_c_scope_28433: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_28621: {
                                        'port_c_scope_28622: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize]
                                                * CGlobals::Nuo[spin as usize]
                                            {
                                                'port_c_scope_28626: {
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
                            'port_c_scope_28434: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_28438: {
                                        'port_c_scope_28439: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < 3 as ::core::ffi::c_int {
                                                'port_c_scope_28443: {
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
                                                    'port_c_scope_28449: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l < CGlobals::No[spin as usize] {
                                                            'port_c_scope_28486: {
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
    'port_c_scope_28142: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_28356: {
                'port_c_scope_28357: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_28361: {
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
    'port_c_scope_28143: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_28305: {
                'port_c_scope_28306: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_28310: {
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
    'port_c_scope_28148: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28228: {
                'port_c_scope_28229: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28244: {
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
    'port_c_scope_28150: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28170: {
                'port_c_scope_28171: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28187: {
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
    'port_c_scope_25941: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_28050: {
                let fresh23 = &raw mut *A11.offset(m as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_28052: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_28056: {
                            let fresh24 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh24 = malloc(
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
    Calc_Guiding_Functions_1(CGlobals::PF1);
    Calc_FR_1(CGlobals::PF1);
    'port_c_scope_25945: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_27981: {
                'port_c_scope_27982: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int {
                        'port_c_scope_27986: {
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
    'port_c_scope_25946: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_27544: {
                'port_c_scope_27545: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_27549: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_ABC_A11(spin, k1, k2, k3, CGlobals::PF1, A11, eval);
                            sum00 = 0.0f64;
                            sum01 = 0.0f64;
                            sum02 = 0.0f64;
                            'port_c_scope_27557: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_27819: {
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
                            'port_c_scope_27564: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_27659: {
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
    'port_c_scope_25947: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_27412: {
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
    'port_c_scope_25948: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_27053: {
                'port_c_scope_27054: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_27294: {
                            tmp = (Pol2[spin as usize][0 as ::core::ffi::c_int as usize]
                                * CGlobals::rtv[i as usize][1 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][1 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][2 as ::core::ffi::c_int as usize]
                                + Pol2[spin as usize][2 as ::core::ffi::c_int as usize]
                                    * CGlobals::rtv[i as usize][3 as ::core::ffi::c_int as usize])
                                / (2.0f64 * PI);
                            while tmp < 0.0f64 {
                                'port_c_scope_27319: {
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
        'port_c_scope_26944: {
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
    'port_c_scope_26027: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_26047: {
                'port_c_scope_26048: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_26064: {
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
    'port_c_scope_24646: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_25896: {
                let fresh19 = &raw mut *kpath_s.offset(i as isize);
                *fresh19 = malloc(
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
    'port_c_scope_24648: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_25858: {
                let fresh20 = &raw mut *kpath_e.offset(i as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A11 = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_24650: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_25786: {
                let fresh21 = &raw mut *A11.offset(m as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_25788: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_25792: {
                            let fresh22 = &raw mut *(*A11.offset(m as isize)).offset(i as isize);
                            *fresh22 = malloc(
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
    'port_c_scope_24679: {
        p = 0 as ::core::ffi::c_int;
        while p < nkpath {
            'port_c_scope_24816: {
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
                'port_c_scope_24829: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop <= Nk {
                        'port_c_scope_24833: {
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
                            'port_c_scope_24841: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_24870: {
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
    'port_c_scope_24680: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_24793: {
                free(*kpath_s.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_s as *mut ::core::ffi::c_void);
    'port_c_scope_24682: {
        i = 0 as ::core::ffi::c_int;
        while i < nkpath {
            'port_c_scope_24762: {
                free(*kpath_e.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath_e as *mut ::core::ffi::c_void);
    'port_c_scope_24684: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_24704: {
                'port_c_scope_24705: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_24721: {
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
    'port_c_scope_10252: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_10320: {
                'port_c_scope_10321: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_11847: {
                            'port_c_scope_11848: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_11852: {
                                        'port_c_scope_11853: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_11857: {
                                                    'port_c_scope_11858: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_11862: {
                                                                'port_c_scope_11863: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_11867: {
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
                'port_c_scope_10322: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_10450: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_10457: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_10761: {
                                        'port_c_scope_10762: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::No[spin as usize] {
                                                'port_c_scope_10766: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_10769: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_10818: {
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
                            'port_c_scope_10463: {
                                l1 = -Ra;
                                while l1 <= Ra {
                                    'port_c_scope_10467: {
                                        'port_c_scope_10468: {
                                            l2 = -Rb;
                                            while l2 <= Rb {
                                                'port_c_scope_10472: {
                                                    'port_c_scope_10473: {
                                                        l3 = -Rc;
                                                        while l3 <= Rc {
                                                            'port_c_scope_10477: {
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_10481: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_10485: {
                                                                            'port_c_scope_10486: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_10490: {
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
                'port_c_scope_10323: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_10327: {
                            'port_c_scope_10328: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_10332: {
                                        'port_c_scope_10333: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_10337: {
                                                    'port_c_scope_10338: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_10342: {
                                                                'port_c_scope_10343: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_10347: {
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
    'port_c_scope_12139: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_12223: {
                'port_c_scope_12224: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_13343: {
                            'port_c_scope_13344: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_13348: {
                                        'port_c_scope_13349: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_13353: {
                                                    'port_c_scope_13354: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_13427: {
                                                                'port_c_scope_13428: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_13432: {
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
                                                    'port_c_scope_13355: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_13359: {
                                                                'port_c_scope_13360: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_13364: {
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
                'port_c_scope_12225: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_12423: {
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_12430: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_13109: {
                                        'port_c_scope_13110: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::No[spin as usize] {
                                                'port_c_scope_13114: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_13117: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_13162: {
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
                            'port_c_scope_12431: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_12928: {
                                        'port_c_scope_12929: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < CGlobals::Nuo[spin as usize] {
                                                'port_c_scope_12933: {
                                                    sum0 = 0.0f64;
                                                    sum1 = 0.0f64;
                                                    'port_c_scope_12936: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_12985: {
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
                            'port_c_scope_12442: {
                                l1 = -Ra;
                                while l1 <= Ra {
                                    'port_c_scope_12446: {
                                        'port_c_scope_12447: {
                                            l2 = -Rb;
                                            while l2 <= Rb {
                                                'port_c_scope_12451: {
                                                    'port_c_scope_12452: {
                                                        l3 = -Rc;
                                                        while l3 <= Rc {
                                                            'port_c_scope_12456: {
                                                                kRn = k1
                                                                    * l1 as ::core::ffi::c_double
                                                                    + k2 * l2
                                                                        as ::core::ffi::c_double
                                                                    + k3 * l3
                                                                        as ::core::ffi::c_double;
                                                                si = sin(2.0f64 * PI * kRn);
                                                                co = cos(2.0f64 * PI * kRn);
                                                                'port_c_scope_12460: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_12582: {
                                                                            'port_c_scope_12583: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_12587: {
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
                                                                'port_c_scope_12461: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < CGlobals::Nuo
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_12465: {
                                                                            'port_c_scope_12466: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::MatDim {
                                                                                    'port_c_scope_12470: {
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
                'port_c_scope_12226: {
                    l1 = -Ra;
                    while l1 <= Ra {
                        'port_c_scope_12230: {
                            'port_c_scope_12231: {
                                l2 = -Rb;
                                while l2 <= Rb {
                                    'port_c_scope_12235: {
                                        'port_c_scope_12236: {
                                            l3 = -Rc;
                                            while l3 <= Rc {
                                                'port_c_scope_12240: {
                                                    'port_c_scope_12241: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::No[spin as usize] {
                                                            'port_c_scope_12324: {
                                                                'port_c_scope_12325: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_12329: {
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
                                                    'port_c_scope_12242: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::Nuo[spin as usize] {
                                                            'port_c_scope_12246: {
                                                                'port_c_scope_12247: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::MatDim {
                                                                        'port_c_scope_12251: {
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
    'port_c_scope_15802: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_20037: {
                let fresh14 = &raw mut *dHk.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_15804: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_19996: {
                let fresh15 = &raw mut *dSk.offset(i as isize);
                *fresh15 = malloc(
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
    'port_c_scope_15813: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_19637: {
                'port_c_scope_19638: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_19642: {
                            'port_c_scope_19643: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_19755: {
                                        *(*(*ABC11.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_19644: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_19692: {
                                        *(*(*ABC12.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                        *(*(*ABC21.offset(m as isize)).offset(i as isize))
                                            .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                            'port_c_scope_19645: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::Nuo[spin as usize]
                                    * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_19649: {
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
    'port_c_scope_15816: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_17776: {
                'port_c_scope_17777: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_17781: {
                            'port_c_scope_17782: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_17786: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_17789: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_17793: {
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
                                                    'port_c_scope_17807: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_17811: {
                                                                'port_c_scope_17812: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_17816: {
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
                                                                                'port_c_scope_17827: {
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
                                                                                'port_c_scope_17830: {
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
                                                                                'port_c_scope_17833: {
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
                                                                                'port_c_scope_17834: {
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
    'port_c_scope_15818: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_17618: {
                'port_c_scope_17619: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_17623: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_17625: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_17648: {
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
    'port_c_scope_15819: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::No[spin as usize] {
            'port_c_scope_17461: {
                'port_c_scope_17462: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_17466: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_17468: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_17491: {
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
    'port_c_scope_15820: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_17320: {
                'port_c_scope_17321: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_17325: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_17327: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_17350: {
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
    'port_c_scope_15821: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Nuo[spin as usize] {
            'port_c_scope_17162: {
                'port_c_scope_17163: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_17167: {
                            csum = Complex(0.0f64, 0.0f64);
                            'port_c_scope_17169: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::MatDim {
                                    'port_c_scope_17193: {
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
    'port_c_scope_15832: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_15987: {
                'port_c_scope_15988: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_16815: {
                            ln = CGlobals::No[spin as usize] + n;
                            en = *eval.offset(ln as isize);
                            'port_c_scope_16818: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::No[spin as usize] {
                                    'port_c_scope_16822: {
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
                'port_c_scope_15993: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_16547: {
                            lm = CGlobals::No[spin as usize] + m;
                            em = *eval.offset(lm as isize);
                            'port_c_scope_16550: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::No[spin as usize] {
                                    'port_c_scope_16554: {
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
                'port_c_scope_15998: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_16361: {
                            'port_c_scope_16362: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_16366: {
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
                'port_c_scope_15999: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_16243: {
                            'port_c_scope_16244: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_16248: {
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
                'port_c_scope_16000: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_16125: {
                            'port_c_scope_16126: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::No[spin as usize] {
                                    'port_c_scope_16130: {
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
                'port_c_scope_16001: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::No[spin as usize] {
                        'port_c_scope_16005: {
                            'port_c_scope_16006: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::Nuo[spin as usize] {
                                    'port_c_scope_16010: {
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
    'port_c_scope_15836: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15944: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_15838: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15914: {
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
    'port_c_scope_6939: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_7768: {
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
    'port_c_scope_6940: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_6944: {
                'port_c_scope_6945: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_6949: {
                            'port_c_scope_6950: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_7136: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_7139: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_7143: {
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
                                                    'port_c_scope_7154: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_7158: {
                                                                'port_c_scope_7159: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_7163: {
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
    'port_c_scope_7854: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_10185: {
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
    'port_c_scope_7856: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_10144: {
                let fresh13 = &raw mut *dSk.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_7857: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_10084: {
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
    'port_c_scope_7858: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::MatDim {
            'port_c_scope_9221: {
                'port_c_scope_9222: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::MatDim {
                        'port_c_scope_9226: {
                            'port_c_scope_9227: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_9446: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_9449: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_9453: {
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
                                                    'port_c_scope_9464: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_9468: {
                                                                'port_c_scope_9469: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_9473: {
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
    'port_c_scope_7860: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_7927: {
                'port_c_scope_7928: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::MatDim {
                        'port_c_scope_7932: {
                            em = *eval.offset(m as isize);
                            'port_c_scope_7934: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::MatDim {
                                    'port_c_scope_7938: {
                                        ctmp1.r = (*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + n) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + n) as isize))
                                            .r;
                                        ctmp1.i = (*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + n) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + n) as isize))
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
    'port_c_scope_7861: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_7905: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_7863: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_7875: {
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
    'port_c_scope_22417: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_24589: {
                let fresh17 = &raw mut *dHk.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    dSk = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_22419: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_24548: {
                let fresh18 = &raw mut *dSk.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_22420: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_24461: {
                'port_c_scope_24462: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_24466: {
                            'port_c_scope_24467: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::Nuo[spin as usize]
                                {
                                    'port_c_scope_24471: {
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
    'port_c_scope_22421: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_23002: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_23005: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_23009: {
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
                            'port_c_scope_23023: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_23027: {
                                        'port_c_scope_23028: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_23032: {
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
                                                    'port_c_scope_23037: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < CGlobals::No[spin as usize] {
                                                            'port_c_scope_23537: {
                                                                'port_c_scope_23538: {
                                                                    n = CGlobals::No[spin as usize];
                                                                    while n < CGlobals::MatDim {
                                                                        'port_c_scope_23542: {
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
                                                    'port_c_scope_23038: {
                                                        m = CGlobals::No[spin as usize];
                                                        while m < CGlobals::MatDim {
                                                            'port_c_scope_23042: {
                                                                'port_c_scope_23043: {
                                                                    n = 0 as ::core::ffi::c_int;
                                                                    while n < CGlobals::No
                                                                        [spin as usize]
                                                                    {
                                                                        'port_c_scope_23047: {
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
    'port_c_scope_22423: {
        xyz_i = 0 as ::core::ffi::c_int;
        while xyz_i < 3 as ::core::ffi::c_int {
            'port_c_scope_22490: {
                'port_c_scope_22491: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_22742: {
                            ln = CGlobals::No[spin as usize] + n;
                            en = *eval.offset(ln as isize);
                            'port_c_scope_22745: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::No[spin as usize] {
                                    'port_c_scope_22749: {
                                        em = *eval.offset(m as isize);
                                        d = em - en;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((m * CGlobals::MatDim + ln) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((m * CGlobals::MatDim + ln) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A21.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((m * CGlobals::Nuo[spin as usize] + n) as isize))
                                        .i = ctmp1.r;
                                    }
                                    m += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                'port_c_scope_22492: {
                    m = 0 as ::core::ffi::c_int;
                    while m < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_22496: {
                            lm = CGlobals::No[spin as usize] + m;
                            em = *eval.offset(lm as isize);
                            'port_c_scope_22499: {
                                n = 0 as ::core::ffi::c_int;
                                while n < CGlobals::No[spin as usize] {
                                    'port_c_scope_22503: {
                                        en = *eval.offset(n as isize);
                                        d = em - en;
                                        tmp1 = d / (d * d + del);
                                        ctmp1.r = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((lm * CGlobals::MatDim + n) as isize))
                                        .r - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((lm * CGlobals::MatDim + n) as isize))
                                            .r)
                                            * tmp1;
                                        ctmp1.i = ((*(*dHk.offset(xyz_i as isize))
                                            .offset((lm * CGlobals::MatDim + n) as isize))
                                        .i - em
                                            * (*(*dSk.offset(xyz_i as isize))
                                                .offset((lm * CGlobals::MatDim + n) as isize))
                                            .i)
                                            * tmp1;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((m * CGlobals::No[spin as usize] + n) as isize))
                                        .r = -ctmp1.i;
                                        (*(*(*A12.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(xyz_i as isize))
                                        .offset((m * CGlobals::No[spin as usize] + n) as isize))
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
    'port_c_scope_22424: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_22468: {
                free(*dHk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dHk as *mut ::core::ffi::c_void);
    'port_c_scope_22426: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_22438: {
                free(*dSk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dSk as *mut ::core::ffi::c_void);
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
    let mut WF: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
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
    WF = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    Fk1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
    ) as *mut dcomplex;
    dFk1 = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_20151: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_22287: {
                let fresh16 = &raw mut *dFk1.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::MatDim * CGlobals::MatDim) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_20152: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_22215: {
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
    'port_c_scope_20154: {
        m = 0 as ::core::ffi::c_int;
        while m < 2 as ::core::ffi::c_int {
            'port_c_scope_22125: {
                'port_c_scope_22126: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_22130: {
                            'port_c_scope_22131: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::No[spin as usize] * CGlobals::No[spin as usize]
                                {
                                    'port_c_scope_22135: {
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
    'port_c_scope_20157: {
        m = 0 as ::core::ffi::c_int;
        while m < CGlobals::No[spin as usize] {
            'port_c_scope_21167: {
                'port_c_scope_21168: {
                    n = 0 as ::core::ffi::c_int;
                    while n < CGlobals::No[spin as usize] {
                        'port_c_scope_21172: {
                            'port_c_scope_21173: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_21177: {
                                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                                        Anum = *CGlobals::MP.offset(GA_AN as isize);
                                        'port_c_scope_21180: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_21184: {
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
                                                    'port_c_scope_21198: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_21202: {
                                                                'port_c_scope_21203: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_21207: {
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
                                                                                .r += ctmp2.r * (sx - 0.0f64 * Rx * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * (sy - 0.0f64 * Ry * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .r += ctmp2.r * (sz - 0.0f64 * Rz * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sx - 0.0f64 * Rx * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sy - 0.0f64 * Ry * s);
                                                                            (*(*(*ABC11.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset((n * CGlobals::No[spin as usize] + m) as isize))
                                                                                .i += ctmp2.i * (sz - 0.0f64 * Rz * s);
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
    'port_c_scope_20162: {
        l1 = -Ra;
        while l1 <= Ra {
            'port_c_scope_20635: {
                'port_c_scope_20636: {
                    l2 = -Rb;
                    while l2 <= Rb {
                        'port_c_scope_20640: {
                            'port_c_scope_20641: {
                                l3 = -Rc;
                                while l3 <= Rc {
                                    'port_c_scope_20645: {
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
                                        'port_c_scope_20652: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::No[spin as usize] {
                                                'port_c_scope_20656: {
                                                    'port_c_scope_20657: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::MatDim {
                                                            'port_c_scope_20661: {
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
    'port_c_scope_20168: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::No[spin as usize] {
            'port_c_scope_20541: {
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
    'port_c_scope_20174: {
        p = 0 as ::core::ffi::c_int;
        while p < 3 as ::core::ffi::c_int {
            'port_c_scope_20250: {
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
                    *(*ABC11.offset(1 as ::core::ffi::c_int as isize)).offset(p as isize),
                    &raw mut m,
                );
                'port_c_scope_20259: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] * CGlobals::No[spin as usize] {
                        'port_c_scope_20263: {
                            (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .r = (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .i;
                            (*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .i = -(*(*(*ABC11.offset(1 as ::core::ffi::c_int as isize))
                                .offset(p as isize))
                            .offset(i as isize))
                            .r;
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
    free(WF as *mut ::core::ffi::c_void);
    free(Fk1 as *mut ::core::ffi::c_void);
    'port_c_scope_20179: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_20199: {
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
    'port_c_scope_15421: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_15578: {
                'port_c_scope_15579: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_15583: {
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
    'port_c_scope_15426: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_15470: {
                'port_c_scope_15471: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_15475: {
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
    'port_c_scope_13723: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_13783: {
                'port_c_scope_13784: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14355: {
                            *J1.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_13785: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_14114: {
                            p1 = *CGlobals::TK2i.offset(kloop as isize);
                            p2 = *CGlobals::TK2j.offset(kloop as isize);
                            p3 = *CGlobals::TK2k.offset(kloop as isize);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_14124: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_14128: {
                                        'port_c_scope_14129: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_14133: {
                                                    'port_c_scope_14134: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_14138: {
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
                'port_c_scope_13786: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14090: {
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
                'port_c_scope_13789: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] {
                        'port_c_scope_13793: {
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
    'port_c_scope_14509: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14577: {
                'port_c_scope_14578: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_15150: {
                            *J1.offset(i as isize) = 0.0f64;
                            *J2.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_14579: {
                    kloop = 0 as ::core::ffi::c_int;
                    while kloop < CGlobals::T_knum {
                        'port_c_scope_14784: {
                            p1 = *CGlobals::TK2i.offset(kloop as isize);
                            p2 = *CGlobals::TK2j.offset(kloop as isize);
                            p3 = *CGlobals::TK2k.offset(kloop as isize);
                            k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                            k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                            k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                            Calc_Hk_Sk(Hk, Sk, spin, k1, k2, k3);
                            lapack_zhegvx(CGlobals::MatDim, Hk, Sk, WF, eval);
                            Calc_D(k1, k2, k3, WF, D);
                            'port_c_scope_14794: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < CGlobals::No[spin as usize] {
                                    'port_c_scope_14927: {
                                        'port_c_scope_14928: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_14932: {
                                                    'port_c_scope_14933: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_14937: {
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
                            'port_c_scope_14795: {
                                mu = CGlobals::No[spin as usize];
                                while mu < CGlobals::MatDim {
                                    'port_c_scope_14799: {
                                        'port_c_scope_14800: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::MatDim {
                                                'port_c_scope_14804: {
                                                    'port_c_scope_14805: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < CGlobals::MatDim {
                                                            'port_c_scope_14809: {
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
                'port_c_scope_14580: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14760: {
                            *J1.offset(i as isize) /= CGlobals::tweight;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_14581: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::MatDim * CGlobals::MatDim {
                        'port_c_scope_14736: {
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
                'port_c_scope_14584: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::No[spin as usize] {
                        'port_c_scope_14669: {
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
                'port_c_scope_14588: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Nuo[spin as usize] {
                        'port_c_scope_14592: {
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
    'port_c_scope_10948: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_11335: {
                *D.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_10949: {
        mu = 0 as ::core::ffi::c_int;
        while mu < CGlobals::MatDim {
            'port_c_scope_10953: {
                'port_c_scope_10954: {
                    GA_AN = 1 as ::core::ffi::c_int;
                    while GA_AN <= CGlobals::atomnum {
                        'port_c_scope_10958: {
                            tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                            Anum = *CGlobals::MP.offset(GA_AN as isize);
                            'port_c_scope_10961: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_10965: {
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
                                        'port_c_scope_10976: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_10980: {
                                                    'port_c_scope_10981: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_10985: {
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
    'port_c_scope_13877: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_14059: {
                *S0.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_13878: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_13882: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_13885: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_13889: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *CGlobals::MP.offset(GB_AN as isize);
                            if Rn == 0 as ::core::ffi::c_int {
                                'port_c_scope_13896: {
                                    'port_c_scope_13897: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_13901: {
                                                'port_c_scope_13902: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_13906: {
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
    'port_c_scope_11402: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_11775: {
                *Hk.offset(i as isize) = Complex(0.0f64, 0.0f64);
                *Sk.offset(i as isize) = Complex(0.0f64, 0.0f64);
            }
            i += 1;
        }
    }
    'port_c_scope_11403: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_11407: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_11410: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_11414: {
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
                            'port_c_scope_11425: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_11429: {
                                        'port_c_scope_11430: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_11434: {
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
    'port_c_scope_8137: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MatDim * CGlobals::MatDim {
            'port_c_scope_9097: {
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
    'port_c_scope_8138: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_8317: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *CGlobals::MP.offset(GA_AN as isize);
                'port_c_scope_8320: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_8324: {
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
                            'port_c_scope_8338: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_8342: {
                                        'port_c_scope_8343: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_8347: {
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
    'port_c_scope_8139: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_8151: {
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
