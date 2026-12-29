// Original source: source/TRAN_Calc_SurfGreen.c.
// /**********************************************************************
//   TRAN_Calc_SurfGreen_direct.c:
//
//   TRAN_Calc_SurfGreen_direct.c is a subroutine to calculate the
//   surface Green's function.
//
//   Log of TRAN_Calc_SurfGreen_direct.o
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Lapack_LU_Zinverse(_: ::core::ffi::c_int, _: *mut dcomplex) -> ::core::ffi::c_int;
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
    fn zcopy_(
        n: *mut ::core::ffi::c_int,
        zx: *mut dcomplex,
        incx: *mut ::core::ffi::c_int,
        zy: *mut dcomplex,
        incy: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_SurfGreen_direct(
    mut w: dcomplex,
    mut n: ::core::ffi::c_int,
    mut h00: *mut dcomplex,
    mut h01: *mut dcomplex,
    mut s00: *mut dcomplex,
    mut s01: *mut dcomplex,
    mut iteration_max: ::core::ffi::c_int,
    mut eps: ::core::ffi::c_double,
    mut gr: *mut dcomplex,
) {
    TRAN_Calc_SurfGreen_Normal(w, n, h00, h01, s00, s01, iteration_max, eps, gr);
}
unsafe extern "C" fn TRAN_Calc_SurfGreen_Normal(
    mut w: dcomplex,
    mut n: ::core::ffi::c_int,
    mut h00: *mut dcomplex,
    mut h01: *mut dcomplex,
    mut s00: *mut dcomplex,
    mut s01: *mut dcomplex,
    mut iteration_max: ::core::ffi::c_int,
    mut eps: ::core::ffi::c_double,
    mut gr: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iter: ::core::ffi::c_int = 0;
    let mut a: dcomplex = dcomplex { r: 0., i: 0. };
    let mut b: dcomplex = dcomplex { r: 0., i: 0. };
    let mut rms2: ::core::ffi::c_double = 0.;
    let mut val: ::core::ffi::c_double = 0.;
    let mut cval: dcomplex = dcomplex { r: 0., i: 0. };
    let mut es0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut e00: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut alp: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut bet: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut gr00: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut gr02: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut gr01: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut gt: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    a.r = 1.0f64;
    a.i = 0.0f64;
    b.r = 0.0f64;
    b.i = 0.0f64;
    es0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    e00 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    alp = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    bet = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    gr00 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    gr01 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    gr02 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    gt = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    'port_c_scope_8689: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11224: {
                'port_c_scope_11225: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11229: {
                            (*es0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*es0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8690: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11015: {
                'port_c_scope_11016: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11020: {
                            (*e00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*e00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8691: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_10806: {
                'port_c_scope_10807: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_10811: {
                            (*alp.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                -w.r * (*s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.i
                                    * (*s01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*alp.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                -w.i * (*s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.r
                                    * (*s01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8692: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_10595: {
                'port_c_scope_10596: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_10600: {
                            (*bet.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                -w.r * (*s01.offset(
                                    (n * (i - 1 as ::core::ffi::c_int) + j
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*s01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*bet.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                -w.i * (*s01.offset(
                                    (n * (i - 1 as ::core::ffi::c_int) + j
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*s01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_8693: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_10488: {
                'port_c_scope_10489: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_10493: {
                            (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*es0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*es0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Lapack_LU_Zinverse(n, gr00);
    'port_c_scope_8695: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_10374: {
                'port_c_scope_10375: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_10379: {
                            (*gt.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*gt.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    iter = 1 as ::core::ffi::c_int;
    while iter < iteration_max {
        'port_c_scope_8904: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10259: {
                    'port_c_scope_10260: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10264: {
                                (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        Lapack_LU_Zinverse(n, gr02);
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            gr02,
            &raw mut n,
            bet,
            &raw mut n,
            &raw mut b,
            gr01,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            alp,
            &raw mut n,
            gr01,
            &raw mut n,
            &raw mut b,
            gr00,
            &raw mut n,
        );
        'port_c_scope_8908: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10041: {
                    'port_c_scope_10042: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10046: {
                                (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            gr02,
            &raw mut n,
            alp,
            &raw mut n,
            &raw mut b,
            gr01,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            gr02,
            &raw mut n,
            bet,
            &raw mut n,
            &raw mut b,
            gr00,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bet,
            &raw mut n,
            gr01,
            &raw mut n,
            &raw mut b,
            gr02,
            &raw mut n,
        );
        'port_c_scope_8912: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9799: {
                    'port_c_scope_9800: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9804: {
                                (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            alp,
            &raw mut n,
            gr00,
            &raw mut n,
            &raw mut b,
            gr02,
            &raw mut n,
        );
        'port_c_scope_8914: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9618: {
                    'port_c_scope_9619: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9623: {
                                (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*e00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            alp,
            &raw mut n,
            gr01,
            &raw mut n,
            &raw mut b,
            gr02,
            &raw mut n,
        );
        'port_c_scope_8916: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9479: {
                    'port_c_scope_9480: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9484: {
                                (*alp.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*alp.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bet,
            &raw mut n,
            gr00,
            &raw mut n,
            &raw mut b,
            gr02,
            &raw mut n,
        );
        'port_c_scope_8918: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9319: {
                    'port_c_scope_9320: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9324: {
                                (*bet.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*bet.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*gr02.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        'port_c_scope_8919: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9211: {
                    'port_c_scope_9212: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9216: {
                                (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*es0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        Lapack_LU_Zinverse(n, gr00);
        rms2 = 0.0f64;
        'port_c_scope_8922: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_9053: {
                    'port_c_scope_9054: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_9058: {
                                cval.r = (*gt.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                cval.i = (*gt.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*gr00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                                val = cval.r * cval.r + cval.i * cval.i;
                                if rms2 < val {
                                    'port_c_scope_9064: {
                                        rms2 = val;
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
        rms2 = sqrt(rms2);
        if rms2 < eps {
            break;
        }
        'port_c_scope_8927: {
            'port_c_scope_8928: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_8932: {
                        'port_c_scope_8933: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_8937: {
                                    (*gt.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*gr00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                                    (*gt.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = (*gr00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
        iter += 1;
    }
    if iter >= iteration_max {
        'port_c_scope_8877: {
            printf(
                b"ERROR: TRAN_Calc_SurfGreen: iter=%d itermax=%d, rms2=%le, eps=%le\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                iter,
                iteration_max,
                rms2,
                eps,
            );
        }
    }
    'port_c_scope_8698: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_8767: {
                'port_c_scope_8768: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_8772: {
                            (*gr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*gr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(gt as *mut ::core::ffi::c_void);
    free(gr02 as *mut ::core::ffi::c_void);
    free(gr01 as *mut ::core::ffi::c_void);
    free(gr00 as *mut ::core::ffi::c_void);
    free(bet as *mut ::core::ffi::c_void);
    free(alp as *mut ::core::ffi::c_void);
    free(e00 as *mut ::core::ffi::c_void);
    free(es0 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Calc_SurfGreen_Multiple_Inverse(
    mut w: dcomplex,
    mut n: ::core::ffi::c_int,
    mut h00: *mut ::core::ffi::c_double,
    mut h01: *mut ::core::ffi::c_double,
    mut s00: *mut ::core::ffi::c_double,
    mut s01: *mut ::core::ffi::c_double,
    mut iteration_max: ::core::ffi::c_int,
    mut eps: ::core::ffi::c_double,
    mut gr: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iter: ::core::ffi::c_int = 0;
    let mut a: dcomplex = dcomplex { r: 0., i: 0. };
    let mut b: dcomplex = dcomplex { r: 0., i: 0. };
    let mut rms2: ::core::ffi::c_double = 0.;
    let mut val: ::core::ffi::c_double = 0.;
    let mut cval: dcomplex = dcomplex { r: 0., i: 0. };
    let mut g0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut h0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut hl: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut hr: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmpv1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmpv2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    a.r = 1.0f64;
    a.i = 0.0f64;
    b.r = 0.0f64;
    b.i = 0.0f64;
    g0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    h0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    hl = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    hr = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    tmpv1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    tmpv2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    'port_c_scope_12912: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_13978: {
                'port_c_scope_13979: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_13983: {
                            (*h0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * *s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ) - *h00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                );
                            (*h0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = w.i
                                * *s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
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
    'port_c_scope_12913: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_13843: {
                'port_c_scope_13844: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_13848: {
                            (*hl.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * *s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ) - *h01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                );
                            (*hl.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = w.i
                                * *s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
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
    'port_c_scope_12914: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_13734: {
                'port_c_scope_13735: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_13739: {
                            (*hr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*hl.offset(
                                (n * (i - 1 as ::core::ffi::c_int) + j - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*hr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*hl.offset(
                                (n * (i - 1 as ::core::ffi::c_int) + j - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_12915: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_13627: {
                'port_c_scope_13628: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_13632: {
                            (*g0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*h0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*g0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*h0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Lapack_LU_Zinverse(n, g0);
    iter = 1 as ::core::ffi::c_int;
    while iter < iteration_max {
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            hl,
            &raw mut n,
            g0,
            &raw mut n,
            &raw mut b,
            tmpv1,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            tmpv1,
            &raw mut n,
            hr,
            &raw mut n,
            &raw mut b,
            tmpv2,
            &raw mut n,
        );
        'port_c_scope_13093: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_13398: {
                    'port_c_scope_13399: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_13403: {
                                (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*h0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*h0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        Lapack_LU_Zinverse(n, tmpv2);
        rms2 = 0.0f64;
        'port_c_scope_13096: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_13241: {
                    'port_c_scope_13242: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_13246: {
                                cval.r = (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*g0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                cval.i = (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*g0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                                val = cval.r * cval.r + cval.i * cval.i;
                                if rms2 < val {
                                    'port_c_scope_13252: {
                                        rms2 = val;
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
        rms2 = sqrt(rms2);
        printf(
            b"TRAN_Calc_SurfGreen: iter=%d itermax=%d, rms2=%15.12f, eps=%15.12f\n\0" as *const u8
                as *const ::core::ffi::c_char,
            iter,
            iteration_max,
            rms2,
            eps,
        );
        'port_c_scope_13099: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_13112: {
                    'port_c_scope_13113: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_13117: {
                                (*g0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*g0.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = (*tmpv2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        if rms2 < eps {
            break;
        }
        iter += 1;
    }
    if iter >= iteration_max {
        'port_c_scope_13081: {}
    }
    'port_c_scope_12919: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12971: {
                'port_c_scope_12972: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12976: {
                            (*gr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*g0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*gr.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*g0.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(g0 as *mut ::core::ffi::c_void);
    free(h0 as *mut ::core::ffi::c_void);
    free(hl as *mut ::core::ffi::c_void);
    free(hr as *mut ::core::ffi::c_void);
    free(tmpv1 as *mut ::core::ffi::c_void);
    free(tmpv2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn TRAN_Calc_SurfGreen_transfer(
    mut w: dcomplex,
    mut n: ::core::ffi::c_int,
    mut h00: *mut dcomplex,
    mut h01: *mut dcomplex,
    mut s00: *mut dcomplex,
    mut s01: *mut dcomplex,
    mut iteration_max: ::core::ffi::c_int,
    mut eps: ::core::ffi::c_double,
    mut G00: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut iter: ::core::ffi::c_int = 0;
    let mut a: dcomplex = dcomplex { r: 0., i: 0. };
    let mut b: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cval: dcomplex = dcomplex { r: 0., i: 0. };
    let mut rms2: ::core::ffi::c_double = 0.;
    let mut val: ::core::ffi::c_double = 0.;
    let mut gr00: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut H10: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut H01: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut t_i: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut bar_t_i: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut bar_T_i: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut T_i: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut t_i_old: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut bar_t_i_old: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut bar_T_i_old: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut T_i_old: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tt1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tt2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut n2: ::core::ffi::c_int = 0;
    let mut one: ::core::ffi::c_int = 0;
    n2 = n * n;
    one = 1 as ::core::ffi::c_int;
    a.r = 1.0f64;
    a.i = 0.0f64;
    b.r = 0.0f64;
    b.i = 0.0f64;
    t_i = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    bar_t_i = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    T_i = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    bar_T_i = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    t_i_old = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    bar_t_i_old = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    T_i_old = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    bar_T_i_old = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    tt1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    tt2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    gr00 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    H10 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    H01 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut dcomplex;
    'port_c_scope_14255: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15871: {
                'port_c_scope_15872: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_15876: {
                            (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*gr00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Lapack_LU_Zinverse(n, gr00);
    'port_c_scope_14257: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15653: {
                'port_c_scope_15654: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_15658: {
                            (*H01.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                -w.r * (*s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.i
                                    * (*s01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*H01.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                -w.i * (*s01.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.r
                                    * (*s01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_14258: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_15544: {
                'port_c_scope_15545: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_15549: {
                            (*H10.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*H01.offset(
                                (n * (i - 1 as ::core::ffi::c_int) + j - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*H10.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*H01.offset(
                                (n * (i - 1 as ::core::ffi::c_int) + j - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        &raw mut n,
        &raw mut a,
        gr00,
        &raw mut n,
        H10,
        &raw mut n,
        &raw mut b,
        t_i,
        &raw mut n,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        &raw mut n,
        &raw mut a,
        gr00,
        &raw mut n,
        H01,
        &raw mut n,
        &raw mut b,
        bar_t_i,
        &raw mut n,
    );
    zcopy_(&raw mut n2, t_i, &raw mut one, t_i_old, &raw mut one);
    zcopy_(
        &raw mut n2,
        bar_t_i,
        &raw mut one,
        bar_t_i_old,
        &raw mut one,
    );
    zcopy_(&raw mut n2, t_i, &raw mut one, T_i_old, &raw mut one);
    zcopy_(&raw mut n2, t_i, &raw mut one, T_i, &raw mut one);
    zcopy_(
        &raw mut n2,
        bar_t_i,
        &raw mut one,
        bar_T_i_old,
        &raw mut one,
    );
    iter = 1 as ::core::ffi::c_int;
    while iter < iteration_max {
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            t_i_old,
            &raw mut n,
            bar_t_i_old,
            &raw mut n,
            &raw mut b,
            tt1,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bar_t_i_old,
            &raw mut n,
            t_i_old,
            &raw mut n,
            &raw mut b,
            tt2,
            &raw mut n,
        );
        'port_c_scope_14699: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_15195: {
                    'port_c_scope_15196: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_15200: {
                                (*tt1.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r = -(*tt1.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*tt2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                (*tt1.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i = -(*tt1.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*tt2.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        'port_c_scope_14700: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_15155: {
                    j = i;
                    (*tt1.offset(
                        (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int) as isize,
                    ))
                    .r += 1.0f64;
                }
                i += 1;
            }
        }
        Lapack_LU_Zinverse(n, tt1);
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            t_i_old,
            &raw mut n,
            t_i_old,
            &raw mut n,
            &raw mut b,
            tt2,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            tt1,
            &raw mut n,
            tt2,
            &raw mut n,
            &raw mut b,
            t_i,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bar_t_i_old,
            &raw mut n,
            bar_t_i_old,
            &raw mut n,
            &raw mut b,
            tt2,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            tt1,
            &raw mut n,
            tt2,
            &raw mut n,
            &raw mut b,
            bar_t_i,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bar_T_i_old,
            &raw mut n,
            bar_t_i,
            &raw mut n,
            &raw mut b,
            bar_T_i,
            &raw mut n,
        );
        b.r = 1.0f64;
        b.i = 0.0f64;
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            bar_T_i_old,
            &raw mut n,
            t_i,
            &raw mut n,
            &raw mut b,
            T_i,
            &raw mut n,
        );
        b.r = 0.0f64;
        b.i = 0.0f64;
        rms2 = 0.0f64;
        'port_c_scope_14713: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_14792: {
                    'port_c_scope_14793: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_14797: {
                                cval.r = (*T_i.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - (*T_i_old.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r;
                                cval.i = (*T_i.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i - (*T_i_old.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i;
                                val = cval.r * cval.r + cval.i * cval.i;
                                rms2 = if rms2 > val { rms2 } else { val };
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        rms2 = sqrt(rms2);
        if rms2 < eps {
            break;
        }
        zcopy_(&raw mut n2, t_i, &raw mut one, t_i_old, &raw mut one);
        zcopy_(
            &raw mut n2,
            bar_t_i,
            &raw mut one,
            bar_t_i_old,
            &raw mut one,
        );
        zcopy_(&raw mut n2, T_i, &raw mut one, T_i_old, &raw mut one);
        zcopy_(
            &raw mut n2,
            bar_T_i,
            &raw mut one,
            bar_T_i_old,
            &raw mut one,
        );
        iter += 1;
    }
    if iter >= iteration_max {
        'port_c_scope_14671: {
            printf(
                b"ERROR: TRAN_Calc_SurfGreen_trans: iter=%d itermax=%d, rms=%le, eps=%le\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                iter,
                iteration_max,
                rms2,
                eps,
            );
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut n,
        &raw mut n,
        &raw mut n,
        &raw mut a,
        H01,
        &raw mut n,
        T_i,
        &raw mut n,
        &raw mut b,
        G00,
        &raw mut n,
    );
    'port_c_scope_14269: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_14385: {
                'port_c_scope_14386: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_14390: {
                            (*G00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r
                                    - (*G00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*G00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*h00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*G00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Lapack_LU_Zinverse(n, G00);
    free(H01 as *mut ::core::ffi::c_void);
    free(H10 as *mut ::core::ffi::c_void);
    free(gr00 as *mut ::core::ffi::c_void);
    free(tt2 as *mut ::core::ffi::c_void);
    free(tt1 as *mut ::core::ffi::c_void);
    free(T_i_old as *mut ::core::ffi::c_void);
    free(bar_T_i_old as *mut ::core::ffi::c_void);
    free(bar_t_i_old as *mut ::core::ffi::c_void);
    free(t_i_old as *mut ::core::ffi::c_void);
    free(bar_T_i as *mut ::core::ffi::c_void);
    free(T_i as *mut ::core::ffi::c_void);
    free(bar_t_i as *mut ::core::ffi::c_void);
    free(t_i as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
