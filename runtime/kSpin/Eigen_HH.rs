// Original source: source/Eigen_HH.c, compiled without -DSIGMAEK.
// /**********************************************************************
//
//  **********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn dtime(t: *mut ::core::ffi::c_double);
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
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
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

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Eigen_HH(
    mut ac: *mut *mut dcomplex,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EVmax: ::core::ffi::c_int,
    mut ev_flag: ::core::ffi::c_int,
) {
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut ad: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut u: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut b1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut p: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut q: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut tmp0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ss: dcomplex = dcomplex { r: 0., i: 0. };
    let mut D: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut E: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut uu: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphar: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut alphai: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let mut s3: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ar: ::core::ffi::c_double = 0.;
    let mut ai: ::core::ffi::c_double = 0.;
    let mut br: ::core::ffi::c_double = 0.;
    let mut bi: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ks: ::core::ffi::c_int = 0;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut nn: ::core::ffi::c_int = 0;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    n2 = n + 5 as ::core::ffi::c_int;
    ad = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_9925: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_14346: {
                let fresh0 = &raw mut *ad.offset(i as isize);
                *fresh0 = malloc(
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
    'port_c_scope_9935: {
        i = 1 as ::core::ffi::c_int;
        while i <= n + 2 as ::core::ffi::c_int {
            'port_c_scope_14224: {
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
    'port_c_scope_9938: {
        i = 1 as ::core::ffi::c_int;
        while i <= n - 1 as ::core::ffi::c_int {
            'port_c_scope_12835: {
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
                'port_c_scope_12840: {
                    i1 = i + 2 as ::core::ffi::c_int;
                    while i1 <= n - 1 as ::core::ffi::c_int {
                        'port_c_scope_13911: {
                            s2 +=
                                (*(*ac.offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .r * (*(*ac.offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .r + (*(*ac.offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .i * (*(*ac.offset((i1 + 0 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .i + (*(*ac.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .r * (*(*ac.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .r + (*(*ac.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .i * (*(*ac.offset((i1 + 1 as ::core::ffi::c_int) as isize))
                                    .offset(i as isize))
                                .i;
                            *u.offset((i1 + 0 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset((i1 + 0 as ::core::ffi::c_int) as isize))
                            .offset(i as isize);
                            *u.offset((i1 + 1 as ::core::ffi::c_int) as isize) = *(*ac
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize);
                        }
                        i1 += 2 as ::core::ffi::c_int;
                    }
                }
                i1s = n + 1 as ::core::ffi::c_int
                    - (n + 1 as ::core::ffi::c_int - (i + 2 as ::core::ffi::c_int))
                        % 2 as ::core::ffi::c_int;
                'port_c_scope_12842: {
                    i1 = i1s;
                    while i + 2 as ::core::ffi::c_int <= i1 && i1 <= n {
                        'port_c_scope_13800: {
                            s2 += (*(*ac.offset(i1 as isize)).offset(i as isize)).r
                                * (*(*ac.offset(i1 as isize)).offset(i as isize)).r
                                + (*(*ac.offset(i1 as isize)).offset(i as isize)).i
                                    * (*(*ac.offset(i1 as isize)).offset(i as isize)).i;
                            *u.offset(i1 as isize) = *(*ac.offset(i1 as isize)).offset(i as isize);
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
                    'port_c_scope_13707: {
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
                    'port_c_scope_13708: {
                        s3 = sqrt(s3);
                    }
                }
                if ABSTOL < fabs(s2) || i == n - 1 as ::core::ffi::c_int {
                    'port_c_scope_12847: {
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
                        'port_c_scope_12869: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_13238: {
                                    p1.r = 0.0f64;
                                    p1.i = 0.0f64;
                                    'port_c_scope_13241: {
                                        j = i + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_13311: {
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
                        'port_c_scope_12873: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_13076: {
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
                        'port_c_scope_12874: {
                            i1 = i + 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_12878: {
                                    tmp1.r = (*u.offset(i1 as isize)).r;
                                    tmp1.i = (*u.offset(i1 as isize)).i;
                                    tmp2.r = (*q.offset(i1 as isize)).r;
                                    tmp2.i = (*q.offset(i1 as isize)).i;
                                    'port_c_scope_12883: {
                                        j1 = i + 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_12887: {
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
    'port_c_scope_9939: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12764: {
                'port_c_scope_12765: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12769: {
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
        'port_c_scope_12741: {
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
    'port_c_scope_9942: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12680: {
                *D.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset(i as isize)).r;
                *E.offset((i - 1 as ::core::ffi::c_int) as isize) =
                    (*(*ad.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize)).r;
            }
            i += 1;
        }
    }
    lapack_dstevx2(n as INTEGER, EVmax as INTEGER, D, E, ko, ac, ev_flag);
    if measure_time == 1 as ::core::ffi::c_int {
        'port_c_scope_12259: {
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
    if ev_flag != 0 {
        'port_c_scope_10055: {
            'port_c_scope_10056: {
                i = 2 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_12146: {
                        (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .r = (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                        (*(*ad.offset((i - 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize))
                        .i = -(*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
                        (*(*ad.offset(i as isize))
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                        .r = (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).r;
                        (*(*ad.offset(i as isize))
                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                        .i = (*b1.offset((i - 1 as ::core::ffi::c_int) as isize)).i;
                    }
                    i += 1;
                }
            }
            'port_c_scope_10057: {
                k = 1 as ::core::ffi::c_int;
                while k <= EVmax - 3 as ::core::ffi::c_int {
                    'port_c_scope_10775: {
                        'port_c_scope_10776: {
                            nn = 1 as ::core::ffi::c_int;
                            while nn <= n - 1 as ::core::ffi::c_int {
                                'port_c_scope_10780: {
                                    if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                        'port_c_scope_10783: {
                                            tmp0.r = 0.0f64;
                                            tmp0.i = 0.0f64;
                                            tmp1.r = 0.0f64;
                                            tmp1.i = 0.0f64;
                                            tmp2.r = 0.0f64;
                                            tmp2.i = 0.0f64;
                                            tmp3.r = 0.0f64;
                                            tmp3.i = 0.0f64;
                                            'port_c_scope_10792: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_11569: {
                                                        tmp0.r += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r - (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp0.i += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r + (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp1.r += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r - (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp1.i += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r + (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp2.r += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r - (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp2.i += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r + (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp3.r += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r - (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                        tmp3.i += (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .i * (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r + (*(*ad
                                                            .offset((n - nn) as isize))
                                                        .offset(i as isize))
                                                        .r * (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            ss0.r = (*alphar.offset((n - nn) as isize) * tmp0.r
                                                - *alphai.offset((n - nn) as isize) * tmp0.i)
                                                / *uu.offset((n - nn) as isize);
                                            ss0.i = (*alphar.offset((n - nn) as isize) * tmp0.i
                                                + *alphai.offset((n - nn) as isize) * tmp0.r)
                                                / *uu.offset((n - nn) as isize);
                                            ss1.r = (*alphar.offset((n - nn) as isize) * tmp1.r
                                                - *alphai.offset((n - nn) as isize) * tmp1.i)
                                                / *uu.offset((n - nn) as isize);
                                            ss1.i = (*alphar.offset((n - nn) as isize) * tmp1.i
                                                + *alphai.offset((n - nn) as isize) * tmp1.r)
                                                / *uu.offset((n - nn) as isize);
                                            ss2.r = (*alphar.offset((n - nn) as isize) * tmp2.r
                                                - *alphai.offset((n - nn) as isize) * tmp2.i)
                                                / *uu.offset((n - nn) as isize);
                                            ss2.i = (*alphar.offset((n - nn) as isize) * tmp2.i
                                                + *alphai.offset((n - nn) as isize) * tmp2.r)
                                                / *uu.offset((n - nn) as isize);
                                            ss3.r = (*alphar.offset((n - nn) as isize) * tmp3.r
                                                - *alphai.offset((n - nn) as isize) * tmp3.i)
                                                / *uu.offset((n - nn) as isize);
                                            ss3.i = (*alphar.offset((n - nn) as isize) * tmp3.i
                                                + *alphai.offset((n - nn) as isize) * tmp3.r)
                                                / *uu.offset((n - nn) as isize);
                                            'port_c_scope_10801: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_10805: {
                                                        (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r -= ss0.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r
                                                            + ss0.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .i;
                                                        (*(*ac.offset(
                                                            (k + 0 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i -= -ss0.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i
                                                            + ss0.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .r;
                                                        (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r -= ss1.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r
                                                            + ss1.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .i;
                                                        (*(*ac.offset(
                                                            (k + 1 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i -= -ss1.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i
                                                            + ss1.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .r;
                                                        (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r -= ss2.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r
                                                            + ss2.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .i;
                                                        (*(*ac.offset(
                                                            (k + 2 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i -= -ss2.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i
                                                            + ss2.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .r;
                                                        (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .r -= ss3.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r
                                                            + ss3.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .i;
                                                        (*(*ac.offset(
                                                            (k + 3 as ::core::ffi::c_int) as isize,
                                                        ))
                                                        .offset(i as isize))
                                                        .i -= -ss3.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i
                                                            + ss3.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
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
                    k += 4 as ::core::ffi::c_int;
                }
            }
            ks = EVmax - EVmax % 4 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
            'port_c_scope_10059: {
                k = ks;
                while k <= EVmax {
                    'port_c_scope_10365: {
                        'port_c_scope_10366: {
                            nn = 1 as ::core::ffi::c_int;
                            while nn <= n - 1 as ::core::ffi::c_int {
                                'port_c_scope_10370: {
                                    if 1.0e-3f64 * ABSTOL < fabs(*uu.offset((n - nn) as isize)) {
                                        'port_c_scope_10373: {
                                            tmp1.r = 0.0f64;
                                            tmp1.i = 0.0f64;
                                            'port_c_scope_10376: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_10585: {
                                                        tmp1.r +=
                                                            (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r * (*(*ac.offset(k as isize))
                                                                .offset(i as isize))
                                                            .r - (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i * (*(*ac.offset(k as isize))
                                                                .offset(i as isize))
                                                            .i;
                                                        tmp1.i +=
                                                            (*(*ad.offset((n - nn) as isize))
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
                                            'port_c_scope_10379: {
                                                i = n - nn + 1 as ::core::ffi::c_int;
                                                while i <= n {
                                                    'port_c_scope_10383: {
                                                        (*(*ac.offset(k as isize))
                                                            .offset(i as isize))
                                                        .r -= ss.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .r
                                                            + ss.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                                .i;
                                                        (*(*ac.offset(k as isize))
                                                            .offset(i as isize))
                                                        .i -= -ss.r
                                                            * (*(*ad.offset((n - nn) as isize))
                                                                .offset(i as isize))
                                                            .i
                                                            + ss.i
                                                                * (*(*ad
                                                                    .offset((n - nn) as isize))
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
                'port_c_scope_10342: {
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
            'port_c_scope_10062: {
                j = 1 as ::core::ffi::c_int;
                while j <= EVmax {
                    'port_c_scope_10179: {
                        sum = 0.0f64;
                        'port_c_scope_10181: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_10262: {
                                    sum += (*(*ac.offset(j as isize)).offset(i as isize)).r
                                        * (*(*ac.offset(j as isize)).offset(i as isize)).r
                                        + (*(*ac.offset(j as isize)).offset(i as isize)).i
                                            * (*(*ac.offset(j as isize)).offset(i as isize)).i;
                                }
                                i += 1;
                            }
                        }
                        sum = 1.0f64 / sqrt(sum);
                        'port_c_scope_10183: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_10187: {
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
                'port_c_scope_10150: {
                    dtime(&raw mut Etime);
                    printf(
                        b"T5   %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Etime - Stime,
                    );
                }
            }
            'port_c_scope_10064: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_10068: {
                        'port_c_scope_10069: {
                            j = i + 1 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_10073: {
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
        }
    }
    'port_c_scope_9947: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_10032: {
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
#[no_mangle]
pub unsafe extern "C" fn lapack_dstevx2(
    mut N: INTEGER,
    mut EVmax: INTEGER,
    mut D: *mut ::core::ffi::c_double,
    mut E: *mut ::core::ffi::c_double,
    mut W: *mut ::core::ffi::c_double,
    mut ev: *mut *mut dcomplex,
    mut ev_flag: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut JOBZN: *mut ::core::ffi::c_char =
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZV: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"I\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: INTEGER = 0;
    let mut IU: INTEGER = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-14f64;
    let mut M: INTEGER = 0;
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: INTEGER = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut IFAIL: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    let mut INFO: INTEGER = 0;
    IL = 1 as ::core::ffi::c_int as INTEGER;
    IU = EVmax;
    M = (IU as ::core::ffi::c_int - IL as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as INTEGER;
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
    if ev_flag != 0 {
        'port_c_scope_12497: {
            dstevx_(
                JOBZV,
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
        }
    } else {
        'port_c_scope_12498: {
            dstevx_(
                JOBZN,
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
        }
    }
    if ev_flag != 0 {
        'port_c_scope_12422: {
            'port_c_scope_12423: {
                i = 0 as ::core::ffi::c_int;
                while i < EVmax {
                    'port_c_scope_12427: {
                        'port_c_scope_12428: {
                            j = 0 as ::core::ffi::c_int;
                            while j < N {
                                'port_c_scope_12432: {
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
        }
    }
    'port_c_scope_12332: {
        i = EVmax as ::core::ffi::c_int;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_12396: {
                *W.offset(i as isize) = *W.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_12389: {}
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_12368: {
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

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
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
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
}
