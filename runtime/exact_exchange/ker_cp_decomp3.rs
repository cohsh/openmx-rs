// Original source: source/ker_cp_decomp3.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub const RAND_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut I: ::core::ffi::c_int = 0;
    let mut J: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Nd1: ::core::ffi::c_int = 0;
    let mut Ng1: ::core::ffi::c_int = 0;
    let mut Nrank: ::core::ffi::c_int = 0;
    let mut r#loop: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut dx1: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut tensor: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut G: ::core::ffi::c_double = 0.;
    let mut max_diff: ::core::ffi::c_double = 0.;
    let mut xd: ::core::ffi::c_double = 0.;
    let mut yd: ::core::ffi::c_double = 0.;
    let mut zd: ::core::ffi::c_double = 0.;
    let mut xd1: ::core::ffi::c_double = 0.;
    let mut yd1: ::core::ffi::c_double = 0.;
    let mut zd1: ::core::ffi::c_double = 0.;
    let mut ai: ::core::ffi::c_double = 0.;
    let mut aj: ::core::ffi::c_double = 0.;
    let mut ak: ::core::ffi::c_double = 0.;
    let mut sumA: ::core::ffi::c_double = 0.;
    let mut sumB: ::core::ffi::c_double = 0.;
    let mut lambdaF: ::core::ffi::c_double = 0.;
    let mut lambdaG: ::core::ffi::c_double = 0.;
    let mut ScaleFactor: ::core::ffi::c_double = 0.;
    let mut xmin2: ::core::ffi::c_double = 0.;
    let mut xmax2: ::core::ffi::c_double = 0.;
    let mut dx2: ::core::ffi::c_double = 0.;
    let mut xx1: ::core::ffi::c_double = 0.;
    let mut yy1: ::core::ffi::c_double = 0.;
    let mut zz1: ::core::ffi::c_double = 0.;
    let mut xx2: ::core::ffi::c_double = 0.;
    let mut yy2: ::core::ffi::c_double = 0.;
    let mut zz2: ::core::ffi::c_double = 0.;
    let mut fx1: ::core::ffi::c_double = 0.;
    let mut fy1: ::core::ffi::c_double = 0.;
    let mut fz1: ::core::ffi::c_double = 0.;
    let mut fx2: ::core::ffi::c_double = 0.;
    let mut fy2: ::core::ffi::c_double = 0.;
    let mut fz2: ::core::ffi::c_double = 0.;
    let mut al: ::core::ffi::c_double = 1.0f64;
    let mut be: ::core::ffi::c_double = 0.1f64;
    let mut Vec1: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Vec2: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut dFdA: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut dFdB: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    be = pow(1.0f64 / be, 1.0f64 / 6.0f64);
    Nd1 = 2 as ::core::ffi::c_int;
    Nrank = Nd1 * Nd1 * Nd1;
    Ng1 = 12 as ::core::ffi::c_int;
    lambdaF = 1.0f64;
    lambdaG = 0.0f64;
    xmin = 0.0f64;
    xmax = 12.0f64;
    xmin2 = sqrt(xmin);
    xmax2 = sqrt(xmax);
    dx1 = (xmax - xmin) / (Ng1 - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    dx2 = (xmax2 - xmin2) / (Ng1 - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    Vec1 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nrank as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3704: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7910: {
                let fresh0 = &raw mut *Vec1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7912: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7916: {
                            let fresh1 = &raw mut *(*Vec1.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7918: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7922: {
                                        let fresh2 = &raw mut *(*(*Vec1.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Ng1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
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
    Vec2 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nrank as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3706: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7801: {
                let fresh3 = &raw mut *Vec2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7803: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7807: {
                            let fresh4 = &raw mut *(*Vec2.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7809: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7813: {
                                        let fresh5 = &raw mut *(*(*Vec2.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh5 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Ng1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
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
    dFdA = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nrank as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3708: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7692: {
                let fresh6 = &raw mut *dFdA.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7694: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7698: {
                            let fresh7 = &raw mut *(*dFdA.offset(i as isize)).offset(j as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7700: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7704: {
                                        let fresh8 = &raw mut *(*(*dFdA.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh8 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Ng1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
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
    dFdB = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nrank as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3710: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7582: {
                let fresh9 = &raw mut *dFdB.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7584: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7588: {
                            let fresh10 = &raw mut *(*dFdB.offset(i as isize)).offset(j as isize);
                            *fresh10 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7590: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7594: {
                                        let fresh11 = &raw mut *(*(*dFdB.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh11 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Ng1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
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
    if 0 as ::core::ffi::c_int != 0 {
        'port_c_scope_6416: {
            'port_c_scope_6782: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_6786: {
                        'port_c_scope_6787: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_6791: {
                                    xx1 = xmin2 + i1 as ::core::ffi::c_double * dx2;
                                    x = xx1 * xx1;
                                    if I == 0 as ::core::ffi::c_int {
                                        'port_c_scope_7350: {
                                            fx1 = 1.47f64 * exp(-x * x);
                                            fx2 = 1.47f64 * exp(-x * x);
                                        }
                                    } else if I == 1 as ::core::ffi::c_int {
                                        'port_c_scope_7353: {
                                            fx1 = -x * exp(-2.0f64 * x * x);
                                            fx2 = -x * exp(-2.0f64 * x * x);
                                        }
                                    } else if I == 2 as ::core::ffi::c_int {
                                        'port_c_scope_7356: {
                                            fx1 = x * x * exp(-2.0f64 * x * x);
                                            fx2 = x * x * exp(-2.0f64 * x * x);
                                        }
                                    } else if I == 3 as ::core::ffi::c_int {
                                        'port_c_scope_7359: {
                                            fx1 = exp(-5.0f64 * x);
                                            fx2 = exp(-5.0f64 * x);
                                        }
                                    } else if I == 4 as ::core::ffi::c_int {
                                        'port_c_scope_7362: {
                                            fx1 = exp(-12.0f64 * x);
                                            fx2 = exp(-12.0f64 * x);
                                        }
                                    } else {
                                        'port_c_scope_7363: {
                                            fx1 = rnd(1.0f64);
                                            fx2 = rnd(1.0f64);
                                        }
                                    }
                                    'port_c_scope_6795: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_6799: {
                                                yy1 = xmin2 + j1 as ::core::ffi::c_double * dx2;
                                                y = yy1 * yy1;
                                                if I == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_7132: {
                                                        fy1 = 1.47f64 * exp(-y * y);
                                                        fy2 = 1.47f64 * exp(-y * y);
                                                    }
                                                } else if I == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_7135: {
                                                        fy1 = -y * exp(-2.0f64 * y * y);
                                                        fy2 = -y * exp(-2.0f64 * y * y);
                                                    }
                                                } else if I == 2 as ::core::ffi::c_int {
                                                    'port_c_scope_7138: {
                                                        fy1 = y * y * exp(-2.0f64 * y * y);
                                                        fy2 = y * y * exp(-2.0f64 * y * y);
                                                    }
                                                } else if I == 3 as ::core::ffi::c_int {
                                                    'port_c_scope_7141: {
                                                        fy1 = exp(-5.0f64 * y);
                                                        fy2 = exp(-5.0f64 * y);
                                                    }
                                                } else if I == 4 as ::core::ffi::c_int {
                                                    'port_c_scope_7144: {
                                                        fy1 = exp(-12.0f64 * y);
                                                        fy2 = exp(-12.0f64 * y);
                                                    }
                                                } else {
                                                    'port_c_scope_7145: {
                                                        fy1 = rnd(1.0f64);
                                                        fy2 = rnd(1.0f64);
                                                    }
                                                }
                                                'port_c_scope_6803: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_6807: {
                                                            zz1 = xmin2
                                                                + k1 as ::core::ffi::c_double * dx2;
                                                            z = zz1 * zz1;
                                                            if I == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_6866: {
                                                                    fz1 = 1.47f64 * exp(-z * z);
                                                                    fz2 = 1.47f64 * exp(-z * z);
                                                                }
                                                            } else if I == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_6869: {
                                                                    fz1 = -z * exp(-2.0f64 * z * z);
                                                                    fz2 = -z * exp(-2.0f64 * z * z);
                                                                }
                                                            } else if I == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_6872: {
                                                                    fy1 = z
                                                                        * z
                                                                        * exp(-2.0f64 * y * y);
                                                                    fy2 = y
                                                                        * y
                                                                        * exp(-2.0f64 * y * y);
                                                                }
                                                            } else if I == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_6875: {
                                                                    fz1 = exp(-5.0f64 * z);
                                                                    fz2 = exp(-5.0f64 * z);
                                                                }
                                                            } else if I == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_6878: {
                                                                    fz1 = -exp(-14.0f64
                                                                        * (z - 1.0f64)
                                                                        * (z - 1.0f64));
                                                                    fz2 = -exp(-14.0f64
                                                                        * (z - 1.0f64)
                                                                        * (z - 1.0f64));
                                                                }
                                                            } else if I == 4 as ::core::ffi::c_int {
                                                                'port_c_scope_6881: {
                                                                    fz1 = exp(-12.0f64 * z);
                                                                    fz2 = exp(-12.0f64 * z);
                                                                }
                                                            } else {
                                                                'port_c_scope_6882: {
                                                                    fz1 = rnd(1.0f64);
                                                                    fz2 = rnd(1.0f64);
                                                                }
                                                            }
                                                            *(*(*(*Vec1.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) = fx1 * fy1 * fz1;
                                                            *(*(*(*Vec2.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) = fx2 * fy2 * fz2;
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    I += 1;
                }
            }
        }
    } else {
        'port_c_scope_6417: {
            I = 0 as ::core::ffi::c_int;
            'port_c_scope_6419: {
                i = 0 as ::core::ffi::c_int;
                while i < Nd1 {
                    'port_c_scope_6423: {
                        'port_c_scope_6424: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Nd1 {
                                'port_c_scope_6428: {
                                    'port_c_scope_6429: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Nd1 {
                                            'port_c_scope_6433: {
                                                'port_c_scope_6434: {
                                                    i1 = 0 as ::core::ffi::c_int;
                                                    while i1 < Ng1 {
                                                        'port_c_scope_6441: {
                                                            xx1 = xmin2
                                                                + i1 as ::core::ffi::c_double * dx2;
                                                            x = xx1 * xx1;
                                                            if i == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_6678: {
                                                                    fx1 = exp(-al * x * x);
                                                                    fx2 = fx1;
                                                                }
                                                            } else if i == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_6681: {
                                                                    fx1 = -0.1f64 / (x + 1.0f64);
                                                                    fx2 = 0.1f64 * x;
                                                                }
                                                            }
                                                            'port_c_scope_6445: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < Ng1 {
                                                                    'port_c_scope_6449: {
                                                                        yy1 = xmin2 + j1 as ::core::ffi::c_double * dx2;
                                                                        y = yy1 * yy1;
                                                                        if j == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6601: {
                                                                                fy1 = exp(-al
                                                                                    * y
                                                                                    * y);
                                                                                fy2 = fy1;
                                                                            }
                                                                        } else if j == 1
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6604: {
                                                                                fy1 = -0.1f64
                                                                                    / (y + 1.0f64);
                                                                                fy2 = 0.1f64 * y;
                                                                            }
                                                                        }
                                                                        'port_c_scope_6453: {
                                                                            k1 = 0 as ::core::ffi::c_int;
                                                                            while k1 < Ng1 {
                                                                                'port_c_scope_6457: {
                                                                                    zz1 = xmin2 + k1 as ::core::ffi::c_double * dx2;
                                                                                    z = zz1 * zz1;
                                                                                    if k == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6522: {
                                                                                            fz1 = exp(-al * z * z);
                                                                                            fz2 = fz1;
                                                                                        }
                                                                                    } else if k == 1 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6525: {
                                                                                            fz1 = -0.1f64 / (z + 1.0f64);
                                                                                            fz2 = 0.1f64 * z;
                                                                                        }
                                                                                    }
                                                                                    *(*(*(*Vec1.offset(I as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize) = fx1 * fy1 * fz1;
                                                                                    *(*(*(*Vec2.offset(I as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize) = fx2 * fy2 * fz2;
                                                                                }
                                                                                k1 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    j1 += 1;
                                                                }
                                                            }
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                                I += 1;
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
        }
    }
    ScaleFactor = 1.0e-5f64;
    po = 0 as ::core::ffi::c_int;
    r#loop = 1 as ::core::ffi::c_int;
    loop {
        'port_c_scope_3827: {
            F = 0.0f64;
            max_diff = -1.0f64;
            'port_c_scope_3841: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 < Ng1 {
                    'port_c_scope_6051: {
                        xx1 = xmin2 + i1 as ::core::ffi::c_double * dx2;
                        x1 = xx1 * xx1;
                        'port_c_scope_6054: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 {
                                'port_c_scope_6058: {
                                    yy1 = xmin2 + j1 as ::core::ffi::c_double * dx2;
                                    y1 = yy1 * yy1;
                                    'port_c_scope_6061: {
                                        k1 = 0 as ::core::ffi::c_int;
                                        while k1 < Ng1 {
                                            'port_c_scope_6065: {
                                                zz1 = xmin2 + k1 as ::core::ffi::c_double * dx2;
                                                z1 = zz1 * zz1;
                                                'port_c_scope_6068: {
                                                    i2 = 0 as ::core::ffi::c_int;
                                                    while i2 < Ng1 {
                                                        'port_c_scope_6072: {
                                                            xx2 = xmin2
                                                                + i2 as ::core::ffi::c_double * dx2;
                                                            x2 = xx2 * xx2;
                                                            xd = x1 + x2;
                                                            'port_c_scope_6076: {
                                                                j2 = 0 as ::core::ffi::c_int;
                                                                while j2 < Ng1 {
                                                                    'port_c_scope_6080: {
                                                                        yy2 = xmin2 + j2 as ::core::ffi::c_double * dx2;
                                                                        y2 = yy2 * yy2;
                                                                        yd = y1 + y2;
                                                                        'port_c_scope_6084: {
                                                                            k2 = 0 as ::core::ffi::c_int;
                                                                            while k2 < Ng1 {
                                                                                'port_c_scope_6088: {
                                                                                    zz2 = xmin2 + k2 as ::core::ffi::c_double * dx2;
                                                                                    z2 = zz2 * zz2;
                                                                                    zd = z1 + z2;
                                                                                    tensor = 0.0f64;
                                                                                    'port_c_scope_6093: {
                                                                                        I = 0 as ::core::ffi::c_int;
                                                                                        while I
                                                                                            < Nrank
                                                                                        {
                                                                                            'port_c_scope_6170: {
                                                                                                tensor
                                                                                                    += *(*(*(*Vec1.offset(I as isize)).offset(i1 as isize))
                                                                                                        .offset(j1 as isize))
                                                                                                        .offset(k1 as isize)
                                                                                                        * *(*(*(*Vec2.offset(I as isize)).offset(i2 as isize))
                                                                                                            .offset(j2 as isize))
                                                                                                            .offset(k2 as isize);
                                                                                            }
                                                                                            I += 1;
                                                                                        }
                                                                                    }
                                                                                    d = tensor
                                                                                        - 1.0f64 / (xd * xd + yd * yd + zd * zd + 0.1f64);
                                                                                    if max_diff
                                                                                        < fabs(d)
                                                                                    {
                                                                                        'port_c_scope_6108: {
                                                                                            max_diff = fabs(d);
                                                                                            xd1 =
                                                                                                xd;
                                                                                            yd1 =
                                                                                                yd;
                                                                                            zd1 =
                                                                                                zd;
                                                                                        }
                                                                                    }
                                                                                    F += lambdaF
                                                                                        * d
                                                                                        * d;
                                                                                }
                                                                                k2 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    j2 += 1;
                                                                }
                                                            }
                                                        }
                                                        i2 += 1;
                                                    }
                                                }
                                            }
                                            k1 += 1;
                                        }
                                    }
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }
            'port_c_scope_3842: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_5599: {
                        'port_c_scope_5600: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_5604: {
                                    xx1 = xmin2 + i1 as ::core::ffi::c_double * dx2;
                                    x1 = xx1 * xx1;
                                    'port_c_scope_5607: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5611: {
                                                yy1 = xmin2 + j1 as ::core::ffi::c_double * dx2;
                                                y1 = yy1 * yy1;
                                                'port_c_scope_5614: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5618: {
                                                            zz1 = xmin2
                                                                + k1 as ::core::ffi::c_double * dx2;
                                                            z1 = zz1 * zz1;
                                                            sumA = 0.0f64;
                                                            sumB = 0.0f64;
                                                            'port_c_scope_5623: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 < Ng1 {
                                                                    'port_c_scope_5678: {
                                                                        xx2 = xmin2 + i2 as ::core::ffi::c_double * dx2;
                                                                        x2 = xx2 * xx2;
                                                                        xd = x1 + x2;
                                                                        'port_c_scope_5682: {
                                                                            j2 = 0 as ::core::ffi::c_int;
                                                                            while j2 < Ng1 {
                                                                                'port_c_scope_5686: {
                                                                                    yy2 = xmin2 + j2 as ::core::ffi::c_double * dx2;
                                                                                    y2 = yy2 * yy2;
                                                                                    yd = y1 + y2;
                                                                                    'port_c_scope_5690: {
                                                                                        k2 = 0 as ::core::ffi::c_int;
                                                                                        while k2
                                                                                            < Ng1
                                                                                        {
                                                                                            'port_c_scope_5694: {
                                                                                                zz2 = xmin2 + k2 as ::core::ffi::c_double * dx2;
                                                                                                z2 = zz2 * zz2;
                                                                                                zd = z1 + z2;
                                                                                                tensor = 0.0f64;
                                                                                                'port_c_scope_5699: {
                                                                                                    J = 0 as ::core::ffi::c_int;
                                                                                                    while J < Nrank {
                                                                                                        'port_c_scope_5790: {
                                                                                                            tensor
                                                                                                                += *(*(*(*Vec1.offset(J as isize)).offset(i1 as isize))
                                                                                                                    .offset(j1 as isize))
                                                                                                                    .offset(k1 as isize)
                                                                                                                    * *(*(*(*Vec2.offset(J as isize)).offset(i2 as isize))
                                                                                                                        .offset(j2 as isize))
                                                                                                                        .offset(k2 as isize);
                                                                                                        }
                                                                                                        J += 1;
                                                                                                    }
                                                                                                }
                                                                                                d = tensor
                                                                                                    - 1.0f64 / (xd * xd + yd * yd + zd * zd + 0.1f64);
                                                                                                sumA
                                                                                                    += 2.0f64 * d
                                                                                                        * *(*(*(*Vec2.offset(I as isize)).offset(i2 as isize))
                                                                                                            .offset(j2 as isize))
                                                                                                            .offset(k2 as isize);
                                                                                                sumB
                                                                                                    += 2.0f64 * d
                                                                                                        * *(*(*(*Vec1.offset(I as isize)).offset(i2 as isize))
                                                                                                            .offset(j2 as isize))
                                                                                                            .offset(k2 as isize);
                                                                                            }
                                                                                            k2 += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                j2 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    i2 += 1;
                                                                }
                                                            }
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) = lambdaF * sumA;
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) = lambdaF * sumB;
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    I += 1;
                }
            }
            G = 0.0f64;
            'port_c_scope_3844: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_5139: {
                        'port_c_scope_5140: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5441: {
                                    'port_c_scope_5442: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5446: {
                                                'port_c_scope_5447: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5451: {
                                                            d = *(*(*(*Vec1.offset(I as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize)
                                                                - *(*(*(*Vec1.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                            d = *(*(*(*Vec2.offset(I as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize)
                                                                - *(*(*(*Vec2.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_5141: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5294: {
                                    'port_c_scope_5295: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_5299: {
                                                'port_c_scope_5300: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5304: {
                                                            d = *(*(*(*Vec1.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(
                                                                (j1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(k1 as isize)
                                                                - *(*(*(*Vec1.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                            d = *(*(*(*Vec2.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(
                                                                (j1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(k1 as isize)
                                                                - *(*(*(*Vec2.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                                j1 += 1;
                            }
                        }
                        'port_c_scope_5142: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5146: {
                                    'port_c_scope_5147: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_5151: {
                                                'port_c_scope_5152: {
                                                    j1 = 0 as ::core::ffi::c_int;
                                                    while j1 < Ng1 {
                                                        'port_c_scope_5156: {
                                                            d = *(*(*(*Vec1.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(
                                                                (k1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) - *(*(*(*Vec1
                                                                .offset(I as isize))
                                                            .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                            d = *(*(*(*Vec2.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(
                                                                (k1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) - *(*(*(*Vec2
                                                                .offset(I as isize))
                                                            .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize);
                                                            G += lambdaG * d * d;
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                                k1 += 1;
                            }
                        }
                    }
                    I += 1;
                }
            }
            'port_c_scope_3845: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_4109: {
                        'port_c_scope_4110: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_4960: {
                                    'port_c_scope_4961: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4965: {
                                                'port_c_scope_4966: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4970: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec1
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec2
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_4111: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4794: {
                                    'port_c_scope_4795: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4799: {
                                                'port_c_scope_4800: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4804: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec1
                                                                        .offset(I as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec2
                                                                        .offset(I as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_4112: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4623: {
                                    'port_c_scope_4624: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                            'port_c_scope_4628: {
                                                'port_c_scope_4629: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4633: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec1
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec2
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(k1 as isize));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_4113: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4457: {
                                    'port_c_scope_4458: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4462: {
                                                'port_c_scope_4463: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4467: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec1
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(
                                                                        (j1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(k1 as isize));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec2
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(
                                                                        (j1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(k1 as isize));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_4114: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4286: {
                                    'port_c_scope_4287: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4291: {
                                                'port_c_scope_4292: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_4296: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(
                                                                    (k1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) - *(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += -2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(
                                                                    (k1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) - *(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_4115: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4119: {
                                    'port_c_scope_4120: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4124: {
                                                'port_c_scope_4125: {
                                                    k1 = 1 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4129: {
                                                            *(*(*(*dFdA.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec1
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec1
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(
                                                                        (k1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ));
                                                            *(*(*(*dFdB.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) += 2.0f64
                                                                * lambdaG
                                                                * (*(*(*(*Vec2
                                                                    .offset(I as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize)
                                                                    - *(*(*(*Vec2
                                                                        .offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .offset(
                                                                        (k1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ));
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    I += 1;
                }
            }
            'port_c_scope_3846: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_3967: {
                        m = 0 as ::core::ffi::c_int;
                        'port_c_scope_3969: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_3973: {
                                    'port_c_scope_3974: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_3978: {
                                                'port_c_scope_3979: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_3983: {
                                                            *(*(*(*Vec1.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) -= ScaleFactor
                                                                * *(*(*(*dFdA.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            *(*(*(*Vec2.offset(I as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize))
                                                            .offset(k1 as isize) -= ScaleFactor
                                                                * *(*(*(*dFdB.offset(I as isize))
                                                                    .offset(i1 as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k1 as isize);
                                                            m += 1;
                                                        }
                                                        k1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    I += 1;
                }
            }
            printf(
                b"loop=%3d F=%12.8f G=%12.8f F+G=%12.8f max_diff=%12.8f %6.3f %6.3f %6.3f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                r#loop,
                F,
                G,
                F + G,
                max_diff,
                xd1,
                yd1,
                zd1,
            );
            if F < 20000.0f64 {
                ScaleFactor = 0.0001f64;
            } else if F < 15000.0f64 {
                ScaleFactor = 0.0060f64;
            } else if F < 12000.0f64 {
                ScaleFactor = 0.0100f64;
            } else if F < 7000.0f64 {
                ScaleFactor = 0.010f64;
            } else if F < 1000.0f64 {
                ScaleFactor = 0.03f64;
            } else if F < 500.0f64 {
                ScaleFactor = 0.10f64;
            } else if F < 100.0f64 {
                ScaleFactor = 0.20f64;
            } else if F < 10.0f64 {
                ScaleFactor = 0.30f64;
            }
            r#loop += 1;
            if F < 1.0e-7f64 {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && r#loop < 200000 as ::core::ffi::c_int) {
            break;
        }
    }
    I = 1 as ::core::ffi::c_int;
    'port_c_scope_3717: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < Ng1 {
            'port_c_scope_3727: {
                'port_c_scope_3728: {
                    j1 = 0 as ::core::ffi::c_int;
                    while j1 < Ng1 {
                        'port_c_scope_3732: {
                            'port_c_scope_3733: {
                                k1 = 0 as ::core::ffi::c_int;
                                while k1 < Ng1 {
                                    'port_c_scope_3737: {
                                        printf(
                                            b"I=%2d i1=%2d j1=%2d k1=%2d Vec=%15.12f %15.12f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            I,
                                            i1,
                                            j1,
                                            k1,
                                            *(*(*(*Vec1.offset(I as isize)).offset(i1 as isize))
                                                .offset(j1 as isize))
                                            .offset(k1 as isize),
                                            *(*(*(*Vec2.offset(I as isize)).offset(i1 as isize))
                                                .offset(j1 as isize))
                                            .offset(k1 as isize),
                                        );
                                    }
                                    k1 += 1;
                                }
                            }
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn rnd(mut width: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    result = rand() as ::core::ffi::c_double;
    result = result * width / RAND_MAX as ::core::ffi::c_double - 0.5f64 * width;
    return result;
}
