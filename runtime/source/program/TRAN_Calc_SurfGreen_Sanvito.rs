// Original source: source/TRAN_Calc_SurfGreen_Sanvito.c (not built by the original makefile).
// This translation uses the source variant identified above.
// /**********************************************************************
//   TRAN_Calc_SurfGreen_Sanvito.c:
//
//   TRAN_Calc_SurfGreen_Sanvito.c is a subroutine to calculate
//   surface Green's function based on the method first developed
//   by S. Sanvito and then extended by J. Taylor.
//
//   Please refer to the below two references:
//                   S. Sanvito et al. Phys. Rev. B 59, 11936 (1999)
//                   J. Taylor et al. Phys. Rev. B 63, 245407 (2001)
//
//   Log of TRAN_Calc_SurfGreen_Sanvito.c
//
//      4/Jan/2013   Released by Y. Xiao
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn asin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn zggevx_(
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_char,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut dcomplex,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_double,
        _: *mut dcomplex,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_double,
        _: *mut ::core::ffi::c_int,
        _: *mut ::core::ffi::c_void,
        _: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
pub unsafe extern "C" fn TRAN_Calc_SurfGreen_Sanvito(
    mut side: ::core::ffi::c_int,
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
    if w.i > 1.0e+8f64 {
        'port_c_scope_19755: {
            TRAN_Calc_SurfGreen_Normal(w, n, h00, h01, s00, s01, iteration_max, eps, gr);
        }
    } else {
        'port_c_scope_19756: {
            TRAN_Calc_SurfGreen_Sanvito12(side, w, n, h00, h01, s00, s01, gr);
        }
    };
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
    'port_c_scope_10031: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12550: {
                'port_c_scope_12551: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12555: {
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
    'port_c_scope_10032: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12341: {
                'port_c_scope_12342: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12346: {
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
    'port_c_scope_10033: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12132: {
                'port_c_scope_12133: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12137: {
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
    'port_c_scope_10034: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11921: {
                'port_c_scope_11922: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11926: {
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
    'port_c_scope_10035: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11814: {
                'port_c_scope_11815: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11819: {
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
    'port_c_scope_10037: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_11700: {
                'port_c_scope_11701: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_11705: {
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
        'port_c_scope_10246: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_11585: {
                    'port_c_scope_11586: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_11590: {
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
        'port_c_scope_10250: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_11367: {
                    'port_c_scope_11368: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_11372: {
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
        'port_c_scope_10254: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_11125: {
                    'port_c_scope_11126: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_11130: {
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
        'port_c_scope_10256: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10944: {
                    'port_c_scope_10945: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10949: {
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
        'port_c_scope_10258: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10805: {
                    'port_c_scope_10806: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10810: {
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
        'port_c_scope_10260: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10661: {
                    'port_c_scope_10662: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10666: {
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
        'port_c_scope_10261: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10553: {
                    'port_c_scope_10554: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10558: {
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
        'port_c_scope_10264: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_10395: {
                    'port_c_scope_10396: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_10400: {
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
                                    'port_c_scope_10406: {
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
        'port_c_scope_10269: {
            'port_c_scope_10270: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_10274: {
                        'port_c_scope_10275: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_10279: {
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
        'port_c_scope_10219: {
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
    'port_c_scope_10040: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_10109: {
                'port_c_scope_10110: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_10114: {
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
unsafe extern "C" fn TRAN_Calc_SurfGreen_Sanvito12(
    mut side: ::core::ffi::c_int,
    mut w: dcomplex,
    mut n: ::core::ffi::c_int,
    mut h00: *mut dcomplex,
    mut h01: *mut dcomplex,
    mut s00: *mut dcomplex,
    mut s01: *mut dcomplex,
    mut gr: *mut dcomplex,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut pi: ::core::ffi::c_double = 0.;
    let mut kr: ::core::ffi::c_double = 0.;
    let mut ki: ::core::ffi::c_double = 0.;
    let mut wr: ::core::ffi::c_double = 0.;
    let mut wi: ::core::ffi::c_double = 0.;
    let mut tempx: ::core::ffi::c_double = 0.;
    let mut tempy: ::core::ffi::c_double = 0.;
    let mut eps: ::core::ffi::c_double = 1.0e-8f64;
    let mut a: dcomplex = dcomplex { r: 0., i: 0. };
    let mut b: dcomplex = dcomplex { r: 0., i: 0. };
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let vla = (n * 2 as ::core::ffi::c_int) as usize;
    let mut r#move: Vec<::core::ffi::c_int> = ::std::vec::from_elem(0, vla);
    let mut K00: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut K01: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut K10: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut t1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut t2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut t3: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut unit: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut block1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut block2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EB: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EA0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EB0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut E0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EA1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EA2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EB1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut EB2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut test1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut test2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut s1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut s2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut s3: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut V1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut V2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut V1t: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut V2t: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut V_inv: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let vla_0 = n as usize;
    let mut BWORK: Vec<::core::ffi::c_char> = ::std::vec::from_elem(0, vla_0);
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    let mut ILO: ::core::ffi::c_int = 0;
    let mut IHI: ::core::ffi::c_int = 0;
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ALPHA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut BETA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut VL: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut VR: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WORKE: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut LSCALE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RSCALE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ABNRM: ::core::ffi::c_double = 0.;
    let mut BBNRM: ::core::ffi::c_double = 0.;
    let mut RCONDE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RCONDV: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    K00 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    K01 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    K10 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    t1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    t2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    t3 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    unit = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    block1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    block2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    EA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    EB = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    E0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    EA0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    EB0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    EA1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    EB1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    EA2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    EB2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    WORKE = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul((2 as ::core::ffi::c_int * 2 as ::core::ffi::c_int * n) as size_t),
    ) as *mut dcomplex;
    VL = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    VR = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut dcomplex;
    ALPHA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    BETA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(6 as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    LSCALE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    RSCALE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    RCONDE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    RCONDV = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    test1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    test2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    s1 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n as size_t))
        as *mut dcomplex;
    s2 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(1 as size_t))
        as *mut dcomplex;
    s3 = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(1 as size_t))
        as *mut dcomplex;
    V1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    V2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    V1t = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    V2t = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    V_inv = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    pi = 3.1415926535f64;
    b.r = 0.0f64;
    b.i = 0.0f64;
    'port_c_scope_12960: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_18953: {
                'port_c_scope_18954: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_18958: {
                            (*K00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*h00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r - (w.r
                                * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r
                                - w.i
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i);
                            (*K00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*h00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i - (w.i
                                * (*s00.offset(
                                    (n * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r
                                + w.r
                                    * (*s00.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if side == 0 as ::core::ffi::c_int {
        'port_c_scope_18101: {
            'port_c_scope_18526: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18741: {
                        'port_c_scope_18742: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18746: {
                                    (*K10.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (w.r
                                        * (*s01.offset(
                                            (n * (j - 1 as ::core::ffi::c_int) + i
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        - w.i
                                            * (*s01.offset(
                                                (n * (j - 1 as ::core::ffi::c_int) + i
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                    (*K10.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i - (w.i
                                        * (*s01.offset(
                                            (n * (j - 1 as ::core::ffi::c_int) + i
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        + w.r
                                            * (*s01.offset(
                                                (n * (j - 1 as ::core::ffi::c_int) + i
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_18527: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18531: {
                        'port_c_scope_18532: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18536: {
                                    (*K01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (w.r
                                        * (*s01.offset(
                                            (n * (i - 1 as ::core::ffi::c_int) + j
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        + w.i
                                            * (*s01.offset(
                                                (n * (i - 1 as ::core::ffi::c_int) + j
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                    (*K01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = -(*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i - (w.i
                                        * (*s01.offset(
                                            (n * (i - 1 as ::core::ffi::c_int) + j
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        - w.r
                                            * (*s01.offset(
                                                (n * (i - 1 as ::core::ffi::c_int) + j
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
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
        'port_c_scope_18102: {
            'port_c_scope_18103: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18320: {
                        'port_c_scope_18321: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18325: {
                                    (*K01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (w.r
                                        * (*s01.offset(
                                            (n * (j - 1 as ::core::ffi::c_int) + i
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        - w.i
                                            * (*s01.offset(
                                                (n * (j - 1 as ::core::ffi::c_int) + i
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                    (*K01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = (*h01.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i - (w.i
                                        * (*s01.offset(
                                            (n * (j - 1 as ::core::ffi::c_int) + i
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        + w.r
                                            * (*s01.offset(
                                                (n * (j - 1 as ::core::ffi::c_int) + i
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_18104: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18108: {
                        'port_c_scope_18109: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18113: {
                                    (*K10.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (w.r
                                        * (*s01.offset(
                                            (n * (i - 1 as ::core::ffi::c_int) + j
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        + w.i
                                            * (*s01.offset(
                                                (n * (i - 1 as ::core::ffi::c_int) + j
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
                                    (*K10.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = -(*h01.offset(
                                        (n * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i - (w.i
                                        * (*s01.offset(
                                            (n * (i - 1 as ::core::ffi::c_int) + j
                                                - 1 as ::core::ffi::c_int)
                                                as isize,
                                        ))
                                        .r
                                        - w.r
                                            * (*s01.offset(
                                                (n * (i - 1 as ::core::ffi::c_int) + j
                                                    - 1 as ::core::ffi::c_int)
                                                    as isize,
                                            ))
                                            .i);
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
    'port_c_scope_12962: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17931: {
                'port_c_scope_17932: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_17936: {
                            (*t1.offset(
                                ((j - 1 as ::core::ffi::c_int) * n + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*K01.offset(
                                ((j - 1 as ::core::ffi::c_int) * n + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*t1.offset(
                                ((j - 1 as ::core::ffi::c_int) * n + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*K01.offset(
                                ((j - 1 as ::core::ffi::c_int) * n + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*unit.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = 0.0f64;
                            (*unit.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = 0.0f64;
                            if i == j {
                                'port_c_scope_17943: {
                                    (*unit.offset(
                                        (n * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = 1.0f64;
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
    'port_c_scope_12963: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_17268: {
                'port_c_scope_17269: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_17273: {
                            (*EA.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = -(*K00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*EA.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*K00.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*EA.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = -(*K10.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*EA.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*K10.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*EA.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*unit.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*EA.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*unit.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*EA.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = 0.0f64;
                            (*EA.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = 0.0f64;
                            (*EB.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*K01.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*EB.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*K01.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*EB.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = 0.0f64;
                            (*EB.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + i
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = 0.0f64;
                            (*EB.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = 0.0f64;
                            (*EB.offset(
                                ((j - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = 0.0f64;
                            (*EB.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*unit.offset(
                                (n * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*EB.offset(
                                ((j + n - 1 as ::core::ffi::c_int) * n * 2 as ::core::ffi::c_int
                                    + (i + n)
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*unit.offset(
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
    m = 2 as ::core::ffi::c_int * n;
    LWORK = 2 as ::core::ffi::c_int * m;
    zggevx_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut m,
        EA,
        &raw mut m,
        EB,
        &raw mut m,
        ALPHA,
        BETA,
        VL,
        &raw mut m,
        VR,
        &raw mut m,
        &raw mut ILO,
        &raw mut IHI,
        LSCALE,
        RSCALE,
        &raw mut ABNRM,
        &raw mut BBNRM,
        RCONDE,
        RCONDV,
        WORKE,
        &raw mut LWORK,
        RWORK,
        IWORK,
        BWORK.as_mut_ptr() as *mut ::core::ffi::c_void,
        &raw mut info,
    );
    'port_c_scope_12967: {
        let mut ar: ::core::ffi::c_double = 0.;
        let mut ai: ::core::ffi::c_double = 0.;
        let mut br: ::core::ffi::c_double = 0.;
        let mut bi: ::core::ffi::c_double = 0.;
        let mut at: ::core::ffi::c_double = 0.;
        let mut bt: ::core::ffi::c_double = 0.;
        'port_c_scope_16590: {
            i = 0 as ::core::ffi::c_int;
            while i < m {
                'port_c_scope_16594: {
                    ar = (*ALPHA.offset(i as isize)).r;
                    ai = (*ALPHA.offset(i as isize)).i;
                    br = (*BETA.offset(i as isize)).r;
                    bi = (*BETA.offset(i as isize)).i;
                    if sqrt(ar * ar + ai * ai) < 1.0e-10f64 {
                        'port_c_scope_16601: {
                            (*E0.offset(i as isize)).r = 0.0f64;
                            (*E0.offset(i as isize)).i = 10.0f64;
                            (*EA0.offset(i as isize)).r = 0.0f64;
                            (*EA0.offset(i as isize)).i = 0.0f64;
                            (*EB0.offset(i as isize)).r = 1.0e+8f64;
                            (*EB0.offset(i as isize)).i = 0.0f64;
                        }
                    } else if sqrt(br * br + bi * bi) < 1.0e-10f64 {
                        'port_c_scope_16604: {
                            (*E0.offset(i as isize)).r = 0.0f64;
                            (*E0.offset(i as isize)).i = -10.0f64;
                            (*EA0.offset(i as isize)).r = 1.0e+8f64;
                            (*EA0.offset(i as isize)).i = 0.0f64;
                            (*EB0.offset(i as isize)).r = 0.0f64;
                            (*EB0.offset(i as isize)).i = 0.0f64;
                        }
                    } else {
                        'port_c_scope_16605: {
                            wr = (br * ar + bi * ai) / (ar * ar + ai * ai);
                            wi = (bi * ar - br * ai) / (ar * ar + ai * ai);
                            (*EB0.offset(i as isize)).r = wr;
                            (*EB0.offset(i as isize)).i = wi;
                            wr = (ar * br + ai * bi) / (br * br + bi * bi);
                            wi = (ai * br - ar * bi) / (br * br + bi * bi);
                            (*EA0.offset(i as isize)).r = wr;
                            (*EA0.offset(i as isize)).i = wi;
                            tempx = wr / sqrt(wr * wr + wi * wi);
                            tempy = wi / sqrt(wr * wr + wi * wi);
                            if fabs(tempx) < 1.0e-10f64 {
                                'port_c_scope_16660: {
                                    if tempy > 0.0f64 {
                                        'port_c_scope_16777: {
                                            kr = pi / 2.0f64;
                                        }
                                    } else {
                                        'port_c_scope_16778: {
                                            kr = pi * 3.0f64 / 2.0f64;
                                        }
                                    }
                                }
                            } else if fabs(tempy) < 1.0e-10f64 {
                                'port_c_scope_16663: {
                                    if tempx > 0.0f64 {
                                        'port_c_scope_16755: {
                                            kr = 0.0f64;
                                        }
                                    } else {
                                        'port_c_scope_16756: {
                                            kr = pi;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_16664: {
                                    if tempx > 0.0f64 && tempy > 0.0f64 {
                                        'port_c_scope_16736: {
                                            kr = asin(tempy);
                                        }
                                    }
                                    if tempx > 0.0f64 && tempy < 0.0f64 {
                                        'port_c_scope_16713: {
                                            kr = asin(tempy) + pi * 2.0f64;
                                        }
                                    }
                                    if tempx < 0.0f64 && tempy > 0.0f64 {
                                        'port_c_scope_16695: {
                                            kr = acos(tempx);
                                        }
                                    }
                                    if tempx < 0.0f64 && tempy < 0.0f64 {
                                        'port_c_scope_16670: {
                                            kr = acos(-tempx) + pi;
                                        }
                                    }
                                }
                            }
                            ki = -0.5f64 * log(wr * wr + wi * wi);
                            (*E0.offset(i as isize)).r = kr;
                            (*E0.offset(i as isize)).i = ki;
                        }
                    }
                }
                i += 1;
            }
        }
    }
    'port_c_scope_12968: {
        let mut mode: ::core::ffi::c_int = 0;
        let mut n1: ::core::ffi::c_int = 0;
        let mut ns1: ::core::ffi::c_int = 0;
        let mut ns2: ::core::ffi::c_int = 0;
        let mut t2r: ::core::ffi::c_double = 0.;
        let mut t2i: ::core::ffi::c_double = 0.;
        let mut r2r: ::core::ffi::c_double = 0.;
        let mut r2i: ::core::ffi::c_double = 0.;
        let mut t3r: ::core::ffi::c_double = 0.;
        let mut t3i: ::core::ffi::c_double = 0.;
        let mut r3r: ::core::ffi::c_double = 0.;
        let mut r3i: ::core::ffi::c_double = 0.;
        let mut temp2r: ::core::ffi::c_double = 0.;
        let mut temp2i: ::core::ffi::c_double = 0.;
        let mut temp3r: ::core::ffi::c_double = 0.;
        let mut temp3i: ::core::ffi::c_double = 0.;
        let mut tempr: ::core::ffi::c_double = 0.;
        let mut tempi: ::core::ffi::c_double = 0.;
        'port_c_scope_15517: {
            i = 0 as ::core::ffi::c_int;
            while i < m {
                'port_c_scope_16023: {
                    if (*E0.offset(i as isize)).i > -eps && (*E0.offset(i as isize)).i < eps {
                        'port_c_scope_16492: {
                            mode = 0 as ::core::ffi::c_int;
                            *r#move.as_mut_ptr().offset(i as isize) = 1000 as ::core::ffi::c_int;
                        }
                    } else if (*E0.offset(i as isize)).i > eps {
                        'port_c_scope_16495: {
                            mode = -(999 as ::core::ffi::c_int);
                            *r#move.as_mut_ptr().offset(i as isize) = 1 as ::core::ffi::c_int;
                        }
                    } else if (*E0.offset(i as isize)).i < -eps {
                        'port_c_scope_16498: {
                            mode = -(999 as ::core::ffi::c_int);
                            *r#move.as_mut_ptr().offset(i as isize) = -(1 as ::core::ffi::c_int);
                        }
                    }
                    if mode == 0 as ::core::ffi::c_int {
                        'port_c_scope_16027: {
                            'port_c_scope_16028: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_16405: {
                                        (*test1.offset(j as isize)).r =
                                            (*VR.offset((i * m + j) as isize)).r;
                                        (*test1.offset(j as isize)).i =
                                            (*VR.offset((i * m + j) as isize)).i;
                                        (*test2.offset(j as isize)).r =
                                            (*test1.offset(j as isize)).r;
                                        (*test2.offset(j as isize)).i =
                                            -(*test1.offset(j as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            a.r = 1.0f64;
                            a.i = 0.0f64;
                            n1 = 1 as ::core::ffi::c_int;
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n1,
                                &raw mut n,
                                &raw mut n,
                                &raw mut a,
                                test2,
                                &raw mut n1,
                                K01,
                                &raw mut n,
                                &raw mut b,
                                s1,
                                &raw mut n1,
                            );
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n1,
                                &raw mut n1,
                                &raw mut n,
                                &raw mut a,
                                s1,
                                &raw mut n1,
                                test1,
                                &raw mut n,
                                &raw mut b,
                                s2,
                                &raw mut n1,
                            );
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n1,
                                &raw mut n,
                                &raw mut n,
                                &raw mut a,
                                test2,
                                &raw mut n1,
                                K10,
                                &raw mut n,
                                &raw mut b,
                                s1,
                                &raw mut n1,
                            );
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n1,
                                &raw mut n1,
                                &raw mut n,
                                &raw mut a,
                                s1,
                                &raw mut n1,
                                test1,
                                &raw mut n,
                                &raw mut b,
                                s3,
                                &raw mut n1,
                            );
                            kr = (*E0.offset(i as isize)).r;
                            ki = (*E0.offset(i as isize)).i;
                            t2r = exp(-ki) * cos(kr);
                            t2i = exp(-ki) * sin(kr);
                            r2r = (*s2.offset(0 as ::core::ffi::c_int as isize)).r;
                            r2i = (*s2.offset(0 as ::core::ffi::c_int as isize)).i;
                            t3r = exp(ki) * cos(kr);
                            t3i = -exp(ki) * sin(kr);
                            r3r = (*s3.offset(0 as ::core::ffi::c_int as isize)).r;
                            r3i = (*s3.offset(0 as ::core::ffi::c_int as isize)).i;
                            temp2i = t2r * r2i + t2i * r2r;
                            temp2r = t2r * r2r - t2i * r2i;
                            temp3i = t3r * r3i + t3i * r3r;
                            temp3r = t3r * r3r - t3i * r3i;
                            tempr = -(temp2i - temp3i);
                            tempi = temp2r - temp3r;
                            if tempr > 0.0f64 {
                                'port_c_scope_16054: {
                                    *r#move.as_mut_ptr().offset(i as isize) =
                                        1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_16055: {
                                    *r#move.as_mut_ptr().offset(i as isize) =
                                        -(1 as ::core::ffi::c_int);
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
        }
        ns1 = 0 as ::core::ffi::c_int;
        ns2 = 0 as ::core::ffi::c_int;
        'port_c_scope_15520: {
            i = 0 as ::core::ffi::c_int;
            while i < m {
                'port_c_scope_15980: {
                    if *r#move.as_mut_ptr().offset(i as isize) == 1 as ::core::ffi::c_int {
                        ns1 += 1;
                    }
                    if *r#move.as_mut_ptr().offset(i as isize) == -(1 as ::core::ffi::c_int) {
                        ns2 += 1;
                    }
                }
                i += 1;
            }
        }
        if ns1 != n || ns2 != n || ns1 + ns2 != m {
            'port_c_scope_15950: {
                printf(
                    b"Determination of left and right going modes are problematic...\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        ns1 = 0 as ::core::ffi::c_int;
        ns2 = 0 as ::core::ffi::c_int;
        'port_c_scope_15524: {
            i = 0 as ::core::ffi::c_int;
            while i < m {
                'port_c_scope_15528: {
                    if *r#move.as_mut_ptr().offset(i as isize) == 1 as ::core::ffi::c_int {
                        'port_c_scope_15531: {
                            (*EA1.offset(ns1 as isize)).r = (*EA0.offset(i as isize)).r;
                            (*EA1.offset(ns1 as isize)).i = (*EA0.offset(i as isize)).i;
                            (*EB1.offset(ns1 as isize)).r = (*EB0.offset(i as isize)).r;
                            (*EB1.offset(ns1 as isize)).i = (*EB0.offset(i as isize)).i;
                            'port_c_scope_15743: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_15755: {
                                        (*V1.offset((ns1 * n + j) as isize)).r =
                                            (*VR.offset((i * m + j) as isize)).r;
                                        (*V1.offset((ns1 * n + j) as isize)).i =
                                            (*VR.offset((i * m + j) as isize)).i;
                                        (*V1t.offset((ns1 * n + j) as isize)).r =
                                            (*VR.offset((i * m + j) as isize)).r;
                                        (*V1t.offset((ns1 * n + j) as isize)).i =
                                            (*VR.offset((i * m + j) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            ns1 = ns1 + 1 as ::core::ffi::c_int;
                        }
                    } else if *r#move.as_mut_ptr().offset(i as isize) == -(1 as ::core::ffi::c_int)
                    {
                        'port_c_scope_15534: {
                            (*EA2.offset(ns2 as isize)).r = (*EA0.offset(i as isize)).r;
                            (*EA2.offset(ns2 as isize)).i = (*EA0.offset(i as isize)).i;
                            (*EB2.offset(ns2 as isize)).r = (*EB0.offset(i as isize)).r;
                            (*EB2.offset(ns2 as isize)).i = (*EB0.offset(i as isize)).i;
                            'port_c_scope_15539: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_15551: {
                                        (*V2.offset((ns2 * n + j) as isize)).r =
                                            (*VR.offset((i * m + j) as isize)).r;
                                        (*V2.offset((ns2 * n + j) as isize)).i =
                                            (*VR.offset((i * m + j) as isize)).i;
                                        (*V2t.offset((ns2 * n + j) as isize)).r =
                                            (*VR.offset((i * m + j) as isize)).r;
                                        (*V2t.offset((ns2 * n + j) as isize)).i =
                                            (*VR.offset((i * m + j) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            ns2 = ns2 + 1 as ::core::ffi::c_int;
                        }
                    }
                }
                i += 1;
            }
        }
    }
    Lapack_LU_Zinverse(n, V1t);
    Lapack_LU_Zinverse(n, V2t);
    'port_c_scope_12971: {
        let mut kr1: ::core::ffi::c_double = 0.;
        let mut kr2: ::core::ffi::c_double = 0.;
        let mut ki1: ::core::ffi::c_double = 0.;
        let mut ki2: ::core::ffi::c_double = 0.;
        let mut n1: ::core::ffi::c_int = 0;
        'port_c_scope_14833: {
            j = 0 as ::core::ffi::c_int;
            while j < n * n {
                'port_c_scope_15453: {
                    (*t1.offset(j as isize)).r = 0.0f64;
                    (*t1.offset(j as isize)).i = 0.0f64;
                    (*t2.offset(j as isize)).r = 0.0f64;
                    (*t2.offset(j as isize)).i = 0.0f64;
                }
                j += 1;
            }
        }
        a.r = 1.0f64;
        a.i = 0.0f64;
        n1 = 1 as ::core::ffi::c_int;
        'port_c_scope_14837: {
            i = 0 as ::core::ffi::c_int;
            while i < n {
                'port_c_scope_14991: {
                    'port_c_scope_14992: {
                        j = 0 as ::core::ffi::c_int;
                        while j < n {
                            'port_c_scope_15338: {
                                (*test1.offset(j as isize)).r =
                                    (*V1.offset((i * n + j) as isize)).r;
                                (*test1.offset(j as isize)).i =
                                    (*V1.offset((i * n + j) as isize)).i;
                                (*test2.offset(j as isize)).r =
                                    (*V1t.offset((j * n + i) as isize)).r;
                                (*test2.offset(j as isize)).i =
                                    (*V1t.offset((j * n + i) as isize)).i;
                            }
                            j += 1;
                        }
                    }
                    zgemm_(
                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        &raw mut n,
                        &raw mut n,
                        &raw mut n1,
                        &raw mut a,
                        test1,
                        &raw mut n,
                        test2,
                        &raw mut n1,
                        &raw mut b,
                        block1,
                        &raw mut n,
                    );
                    kr1 = (*EA1.offset(i as isize)).r;
                    ki1 = (*EA1.offset(i as isize)).i;
                    'port_c_scope_14996: {
                        j = 0 as ::core::ffi::c_int;
                        while j < n {
                            'port_c_scope_15193: {
                                (*test1.offset(j as isize)).r =
                                    (*V2.offset((i * n + j) as isize)).r;
                                (*test1.offset(j as isize)).i =
                                    (*V2.offset((i * n + j) as isize)).i;
                                (*test2.offset(j as isize)).r =
                                    (*V2t.offset((j * n + i) as isize)).r;
                                (*test2.offset(j as isize)).i =
                                    (*V2t.offset((j * n + i) as isize)).i;
                            }
                            j += 1;
                        }
                    }
                    zgemm_(
                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        b"N\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        &raw mut n,
                        &raw mut n,
                        &raw mut n1,
                        &raw mut a,
                        test1,
                        &raw mut n,
                        test2,
                        &raw mut n1,
                        &raw mut b,
                        block2,
                        &raw mut n,
                    );
                    kr2 = (*EB2.offset(i as isize)).r;
                    ki2 = (*EB2.offset(i as isize)).i;
                    'port_c_scope_15000: {
                        j = 0 as ::core::ffi::c_int;
                        while j < n * n {
                            'port_c_scope_15004: {
                                (*t1.offset(j as isize)).r += (*block1.offset(j as isize)).r * kr1
                                    - (*block1.offset(j as isize)).i * ki1;
                                (*t1.offset(j as isize)).i += (*block1.offset(j as isize)).i * kr1
                                    + (*block1.offset(j as isize)).r * ki1;
                                (*t2.offset(j as isize)).r += (*block2.offset(j as isize)).r * kr2
                                    - (*block2.offset(j as isize)).i * ki2;
                                (*t2.offset(j as isize)).i += (*block2.offset(j as isize)).i * kr2
                                    + (*block2.offset(j as isize)).r * ki2;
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
            K10,
            &raw mut n,
            t2,
            &raw mut n,
            &raw mut b,
            block2,
            &raw mut n,
        );
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            K01,
            &raw mut n,
            t1,
            &raw mut n,
            &raw mut b,
            block1,
            &raw mut n,
        );
        'port_c_scope_14840: {
            j = 0 as ::core::ffi::c_int;
            while j < n * n {
                'port_c_scope_14852: {
                    (*V_inv.offset(j as isize)).r = (*block2.offset(j as isize)).r
                        + (*K00.offset(j as isize)).r
                        + (*block1.offset(j as isize)).r;
                    (*V_inv.offset(j as isize)).i = (*block2.offset(j as isize)).i
                        + (*K00.offset(j as isize)).i
                        + (*block1.offset(j as isize)).i;
                }
                j += 1;
            }
        }
        Lapack_LU_Zinverse(n, V_inv);
    }
    'port_c_scope_12972: {
        let mut kr1: ::core::ffi::c_double = 0.;
        let mut kr2: ::core::ffi::c_double = 0.;
        let mut ki1: ::core::ffi::c_double = 0.;
        let mut ki2: ::core::ffi::c_double = 0.;
        let mut n1: ::core::ffi::c_int = 0;
        a.r = 1.0f64;
        a.i = 0.0f64;
        n1 = 1 as ::core::ffi::c_int;
        'port_c_scope_13290: {
            j = 0 as ::core::ffi::c_int;
            while j < n * n {
                'port_c_scope_14754: {
                    (*t1.offset(j as isize)).r = 0.0f64;
                    (*t1.offset(j as isize)).i = 0.0f64;
                    (*t2.offset(j as isize)).r = 0.0f64;
                    (*t2.offset(j as isize)).i = 0.0f64;
                    (*t3.offset(j as isize)).r = 0.0f64;
                    (*t3.offset(j as isize)).i = 0.0f64;
                }
                j += 1;
            }
        }
        if side == 0 as ::core::ffi::c_int {
            'port_c_scope_13402: {
                'port_c_scope_14079: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n {
                        'port_c_scope_14273: {
                            'port_c_scope_14274: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_14647: {
                                        (*test1.offset(j as isize)).r =
                                            (*V2.offset((i * n + j) as isize)).r;
                                        (*test1.offset(j as isize)).i =
                                            (*V2.offset((i * n + j) as isize)).i;
                                        (*test2.offset(j as isize)).r =
                                            (*V2t.offset((j * n + i) as isize)).r;
                                        (*test2.offset(j as isize)).i =
                                            (*V2t.offset((j * n + i) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n,
                                &raw mut n,
                                &raw mut n1,
                                &raw mut a,
                                test1,
                                &raw mut n,
                                test2,
                                &raw mut n1,
                                &raw mut b,
                                block2,
                                &raw mut n,
                            );
                            kr2 = (*EB2.offset(i as isize)).r;
                            ki2 = (*EB2.offset(i as isize)).i;
                            'port_c_scope_14278: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_14502: {
                                        (*test1.offset(j as isize)).r =
                                            (*V1.offset((i * n + j) as isize)).r;
                                        (*test1.offset(j as isize)).i =
                                            (*V1.offset((i * n + j) as isize)).i;
                                        (*test2.offset(j as isize)).r =
                                            (*V1t.offset((j * n + i) as isize)).r;
                                        (*test2.offset(j as isize)).i =
                                            (*V1t.offset((j * n + i) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n,
                                &raw mut n,
                                &raw mut n1,
                                &raw mut a,
                                test1,
                                &raw mut n,
                                test2,
                                &raw mut n1,
                                &raw mut b,
                                block1,
                                &raw mut n,
                            );
                            kr1 = (*EA1.offset(i as isize)).r;
                            ki1 = (*EA1.offset(i as isize)).i;
                            'port_c_scope_14282: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n * n {
                                    'port_c_scope_14286: {
                                        (*t1.offset(j as isize)).r +=
                                            (*block1.offset(j as isize)).r * kr1
                                                - (*block1.offset(j as isize)).i * ki1;
                                        (*t1.offset(j as isize)).i +=
                                            (*block1.offset(j as isize)).i * kr1
                                                + (*block1.offset(j as isize)).r * ki1;
                                        (*t2.offset(j as isize)).r +=
                                            (*block2.offset(j as isize)).r * kr2
                                                - (*block2.offset(j as isize)).i * ki2;
                                        (*t2.offset(j as isize)).i +=
                                            (*block2.offset(j as isize)).i * kr2
                                                + (*block2.offset(j as isize)).r * ki2;
                                        (*t3.offset(j as isize)).r +=
                                            (*block2.offset(j as isize)).r;
                                        (*t3.offset(j as isize)).i +=
                                            (*block2.offset(j as isize)).i;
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
                    t1,
                    &raw mut n,
                    V_inv,
                    &raw mut n,
                    &raw mut b,
                    block1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K01,
                    &raw mut n,
                    block1,
                    &raw mut n,
                    &raw mut b,
                    t1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K10,
                    &raw mut n,
                    t2,
                    &raw mut n,
                    &raw mut b,
                    block1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K00,
                    &raw mut n,
                    t3,
                    &raw mut n,
                    &raw mut b,
                    block2,
                    &raw mut n,
                );
                'port_c_scope_14084: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n * n {
                        'port_c_scope_14088: {
                            (*t2.offset(j as isize)).r =
                                (*block1.offset(j as isize)).r + (*block2.offset(j as isize)).r;
                            (*t2.offset(j as isize)).i =
                                (*block1.offset(j as isize)).i + (*block2.offset(j as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
        } else {
            'port_c_scope_13403: {
                'port_c_scope_13404: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n {
                        'port_c_scope_13598: {
                            'port_c_scope_13599: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_13978: {
                                        (*test1.offset(j as isize)).r =
                                            (*V2.offset((i * n + j) as isize)).r;
                                        (*test1.offset(j as isize)).i =
                                            (*V2.offset((i * n + j) as isize)).i;
                                        (*test2.offset(j as isize)).r =
                                            (*V2t.offset((j * n + i) as isize)).r;
                                        (*test2.offset(j as isize)).i =
                                            (*V2t.offset((j * n + i) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n,
                                &raw mut n,
                                &raw mut n1,
                                &raw mut a,
                                test1,
                                &raw mut n,
                                test2,
                                &raw mut n1,
                                &raw mut b,
                                block2,
                                &raw mut n,
                            );
                            kr2 = (*EA1.offset(i as isize)).r;
                            ki2 = (*EA1.offset(i as isize)).i;
                            'port_c_scope_13603: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n {
                                    'port_c_scope_13833: {
                                        (*test1.offset(j as isize)).r =
                                            (*V1.offset((i * n + j) as isize)).r;
                                        (*test1.offset(j as isize)).i =
                                            (*V1.offset((i * n + j) as isize)).i;
                                        (*test2.offset(j as isize)).r =
                                            (*V1t.offset((j * n + i) as isize)).r;
                                        (*test2.offset(j as isize)).i =
                                            (*V1t.offset((j * n + i) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                            zgemm_(
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char
                                    as *mut ::core::ffi::c_char,
                                &raw mut n,
                                &raw mut n,
                                &raw mut n1,
                                &raw mut a,
                                test1,
                                &raw mut n,
                                test2,
                                &raw mut n1,
                                &raw mut b,
                                block1,
                                &raw mut n,
                            );
                            kr1 = (*EB2.offset(i as isize)).r;
                            ki1 = (*EB2.offset(i as isize)).i;
                            'port_c_scope_13607: {
                                j = 0 as ::core::ffi::c_int;
                                while j < n * n {
                                    'port_c_scope_13611: {
                                        (*t1.offset(j as isize)).r +=
                                            (*block2.offset(j as isize)).r * kr1
                                                - (*block2.offset(j as isize)).i * ki1;
                                        (*t1.offset(j as isize)).i +=
                                            (*block2.offset(j as isize)).i * kr1
                                                + (*block2.offset(j as isize)).r * ki1;
                                        (*t2.offset(j as isize)).r +=
                                            (*block1.offset(j as isize)).r * kr2
                                                - (*block1.offset(j as isize)).i * ki2;
                                        (*t2.offset(j as isize)).i +=
                                            (*block1.offset(j as isize)).i * kr2
                                                + (*block1.offset(j as isize)).r * ki2;
                                        (*t3.offset(j as isize)).r +=
                                            (*block1.offset(j as isize)).r;
                                        (*t3.offset(j as isize)).i +=
                                            (*block1.offset(j as isize)).i;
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
                    t1,
                    &raw mut n,
                    V_inv,
                    &raw mut n,
                    &raw mut b,
                    block1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K10,
                    &raw mut n,
                    block1,
                    &raw mut n,
                    &raw mut b,
                    t1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K01,
                    &raw mut n,
                    t2,
                    &raw mut n,
                    &raw mut b,
                    block1,
                    &raw mut n,
                );
                zgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut a,
                    K00,
                    &raw mut n,
                    t3,
                    &raw mut n,
                    &raw mut b,
                    block2,
                    &raw mut n,
                );
                'port_c_scope_13409: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n * n {
                        'port_c_scope_13413: {
                            (*t2.offset(j as isize)).r =
                                (*block1.offset(j as isize)).r + (*block2.offset(j as isize)).r;
                            (*t2.offset(j as isize)).i =
                                (*block1.offset(j as isize)).i + (*block2.offset(j as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
        }
        Lapack_LU_Zinverse(n, t2);
        zgemm_(
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
            &raw mut n,
            &raw mut n,
            &raw mut n,
            &raw mut a,
            t2,
            &raw mut n,
            t1,
            &raw mut n,
            &raw mut b,
            t3,
            &raw mut n,
        );
        'port_c_scope_13294: {
            j = 0 as ::core::ffi::c_int;
            while j < n * n {
                'port_c_scope_13298: {
                    (*gr.offset(j as isize)).r =
                        -((*V_inv.offset(j as isize)).r + (*t3.offset(j as isize)).r);
                    (*gr.offset(j as isize)).i =
                        -((*V_inv.offset(j as isize)).i + (*t3.offset(j as isize)).i);
                }
                j += 1;
            }
        }
    }
    free(K00 as *mut ::core::ffi::c_void);
    free(K01 as *mut ::core::ffi::c_void);
    free(K10 as *mut ::core::ffi::c_void);
    free(unit as *mut ::core::ffi::c_void);
    free(t1 as *mut ::core::ffi::c_void);
    free(t2 as *mut ::core::ffi::c_void);
    free(t3 as *mut ::core::ffi::c_void);
    free(block1 as *mut ::core::ffi::c_void);
    free(block2 as *mut ::core::ffi::c_void);
    free(EA as *mut ::core::ffi::c_void);
    free(EB as *mut ::core::ffi::c_void);
    free(E0 as *mut ::core::ffi::c_void);
    free(test1 as *mut ::core::ffi::c_void);
    free(test2 as *mut ::core::ffi::c_void);
    free(s1 as *mut ::core::ffi::c_void);
    free(s2 as *mut ::core::ffi::c_void);
    free(s3 as *mut ::core::ffi::c_void);
    free(V1 as *mut ::core::ffi::c_void);
    free(V2 as *mut ::core::ffi::c_void);
    free(V1t as *mut ::core::ffi::c_void);
    free(V2t as *mut ::core::ffi::c_void);
    free(EA0 as *mut ::core::ffi::c_void);
    free(EB0 as *mut ::core::ffi::c_void);
    free(EA1 as *mut ::core::ffi::c_void);
    free(EB1 as *mut ::core::ffi::c_void);
    free(EA2 as *mut ::core::ffi::c_void);
    free(EB2 as *mut ::core::ffi::c_void);
    free(V_inv as *mut ::core::ffi::c_void);
    free(WORKE as *mut ::core::ffi::c_void);
    free(VL as *mut ::core::ffi::c_void);
    free(VR as *mut ::core::ffi::c_void);
    free(ALPHA as *mut ::core::ffi::c_void);
    free(BETA as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(LSCALE as *mut ::core::ffi::c_void);
    free(RSCALE as *mut ::core::ffi::c_void);
    free(RCONDE as *mut ::core::ffi::c_void);
    free(RCONDV as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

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

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_TRAN_Calc_SurfGreen_Sanvito_TRAN_Calc_SurfGreen_Sanvito(
        side: ::core::ffi::c_int,
        w: dcomplex,
        n: ::core::ffi::c_int,
        h00: *mut dcomplex,
        h01: *mut dcomplex,
        s00: *mut dcomplex,
        s01: *mut dcomplex,
        iteration_max: ::core::ffi::c_int,
        eps: ::core::ffi::c_double,
        gr: *mut dcomplex,
    ) {
        super::TRAN_Calc_SurfGreen_Sanvito(side, w, n, h00, h01, s00, s01, iteration_max, eps, gr)
    }
}
