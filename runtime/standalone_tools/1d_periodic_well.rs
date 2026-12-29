// Original source: source/1d_periodic_well.c.
// /*************************************************************************
//   1d_periodic_well.c:
//
//   1d_periodic_well.c is a program to analyze electronic structures of
//   an 1D periodic well model and its dynamical properties in excitations
//   under light irradiation.
//
//   Log of 1d_periodic_well.c:
//
//      03/Dec./2023  Released by T. Ozaki
//
// **************************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut eval: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut si1: ::core::ffi::c_double = 0.;
    let mut co1: ::core::ffi::c_double = 0.;
    let mut si12: ::core::ffi::c_double = 0.;
    let mut co12: ::core::ffi::c_double = 0.;
    let mut G: ::core::ffi::c_double = 0.;
    let mut Gd1: ::core::ffi::c_double = 0.;
    let mut Gd12: ::core::ffi::c_double = 0.;
    let mut Mmax: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_double = 0.;
    let mut k0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut V1: ::core::ffi::c_double = 0.;
    let mut V2: ::core::ffi::c_double = 0.;
    let mut V3: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut Nlayer: ::core::ffi::c_double = 0.;
    let mut Hk: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Coes: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    Mmax = 1000 as ::core::ffi::c_int;
    d1 = 40.0f64;
    d2 = 100.0f64;
    V1 = 0.0f64;
    V2 = 1.0f64;
    V3 = 0.7f64;
    a = d1 + d2;
    N = 2 as ::core::ffi::c_int * Mmax + 1 as ::core::ffi::c_int;
    Nlayer = 10.0f64;
    Hk = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    Coes = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    eval = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    k0 = 0.0f64;
    'port_c_scope_3610: {
        m = 0 as ::core::ffi::c_int;
        while m < N * N {
            'port_c_scope_4418: {
                (*Hk.offset(m as isize)).r = 0.0f64;
                (*Hk.offset(m as isize)).i = 0.0f64;
            }
            m += 1;
        }
    }
    'port_c_scope_3611: {
        m = -Mmax;
        while m <= Mmax {
            'port_c_scope_3923: {
                'port_c_scope_3924: {
                    n = -Mmax;
                    while n <= Mmax {
                        'port_c_scope_3928: {
                            if m == n {
                                'port_c_scope_3931: {
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).r =
                                        2.0f64 * PI * PI / (a * a)
                                            * (k0 - m as ::core::ffi::c_double)
                                            * (k0 - m as ::core::ffi::c_double);
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).r +=
                                        (V1 * d1 + V2 * d2) / a;
                                }
                            } else {
                                'port_c_scope_3932: {
                                    G = (m - n) as ::core::ffi::c_double * 2.0f64 * PI / a;
                                    Gd1 = G * d1;
                                    Gd12 = G * (d1 + d2);
                                    co1 = cos(Gd1);
                                    si1 = sin(Gd1);
                                    co12 = cos(Gd12);
                                    si12 = sin(Gd12);
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).i =
                                        (V1 * (1.0f64 - co1) + V2 * (co1 - co12))
                                            / ((m - n) as ::core::ffi::c_double * 2.0f64 * PI);
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).r =
                                        -(-V1 * si1 + V2 * (si1 - si12))
                                            / ((m - n) as ::core::ffi::c_double * 2.0f64 * PI);
                                    tmp = V3
                                        / (a * (d1 * d1 * G * G
                                            - 4.0f64 * Nlayer * Nlayer * PI * PI));
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).r += tmp
                                        * (d1 * d1 * G * si1 * cos(2.0f64 * Nlayer * PI)
                                            - 2.0f64
                                                * d1
                                                * Nlayer
                                                * PI
                                                * sin(2.0f64 * Nlayer * PI)
                                                * co1);
                                    (*Hk.offset(((n + Mmax) * N + (m + Mmax)) as isize)).i += tmp
                                        * (d1 * d1 * G
                                            - d1 * d1 * G * co1 * cos(2.0f64 * Nlayer * PI)
                                            - 2.0f64
                                                * d1
                                                * Nlayer
                                                * PI
                                                * sin(2.0f64 * Nlayer * PI)
                                                * si1);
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
    lapack_zheevx(N, Hk, Coes, eval);
    'port_c_scope_3613: {
        m = 0 as ::core::ffi::c_int;
        while m < 100 as ::core::ffi::c_int {
            'port_c_scope_3883: {
                printf(
                    b"m=%2d eval=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    m + 1 as ::core::ffi::c_int,
                    *eval.offset(m as isize),
                );
            }
            m += 1;
        }
    }
    m = -(1 as ::core::ffi::c_int) + 19 as ::core::ffi::c_int;
    let mut Ndiv: ::core::ffi::c_int = 0;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut cr: ::core::ffi::c_double = 0.;
    let mut ci: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut kgx: ::core::ffi::c_double = 0.;
    let mut fr: ::core::ffi::c_double = 0.;
    let mut fi: ::core::ffi::c_double = 0.;
    Ndiv = 15000 as ::core::ffi::c_int;
    xmin = -(d1 + d2);
    xmax = d1 + d2 + d1;
    dx = (xmax - xmin) / Ndiv as ::core::ffi::c_double;
    'port_c_scope_3621: {
        i = 0 as ::core::ffi::c_int;
        while i < Ndiv {
            'port_c_scope_3655: {
                x = xmin + i as ::core::ffi::c_double * dx;
                fr = 0.0f64;
                fi = 0.0f64;
                'port_c_scope_3659: {
                    n = -Mmax;
                    while n <= Mmax {
                        'port_c_scope_3680: {
                            cr = (*Coes.offset((m * N + (n + Mmax)) as isize)).r;
                            ci = (*Coes.offset((m * N + (n + Mmax)) as isize)).i;
                            kgx = (k0 - n as ::core::ffi::c_double) * 2.0f64 * PI / a * x;
                            co = cos(kgx);
                            si = sin(kgx);
                            fr += cr * co - ci * si;
                            fi += cr * si + ci * co;
                        }
                        n += 1;
                    }
                }
                printf(
                    b"%15.12f %15.12f %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    x,
                    fr,
                    fi,
                );
            }
            i += 1;
        }
    }
    free(eval as *mut ::core::ffi::c_void);
    free(Coes as *mut ::core::ffi::c_void);
    free(Hk as *mut ::core::ffi::c_void);
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn lapack_zheevx(
    mut N: ::core::ffi::c_int,
    mut A: *mut dcomplex,
    mut Z: *mut dcomplex,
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
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(IFAIL as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub static mut atomnum: ::core::ffi::c_int = 0;
    pub static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub static mut NumCell_1: ::core::ffi::c_int = 0;
    pub static mut NumCell_2: ::core::ffi::c_int = 0;
    pub static mut NumCell_3: ::core::ffi::c_int = 0;
    pub static mut TNum_CWFs: ::core::ffi::c_int = 0;
    pub static mut Num_CWFs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Hop: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
}
