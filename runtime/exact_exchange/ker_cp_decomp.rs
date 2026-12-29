// Original source: source/ker_cp_decomp.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
    let mut dx: ::core::ffi::c_double = 0.;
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
    let mut xd: ::core::ffi::c_double = 0.;
    let mut yd: ::core::ffi::c_double = 0.;
    let mut zd: ::core::ffi::c_double = 0.;
    let mut ai: ::core::ffi::c_double = 0.;
    let mut aj: ::core::ffi::c_double = 0.;
    let mut ak: ::core::ffi::c_double = 0.;
    let mut sumA: ::core::ffi::c_double = 0.;
    let mut sumB: ::core::ffi::c_double = 0.;
    let mut lambdaF: ::core::ffi::c_double = 0.;
    let mut lambdaG: ::core::ffi::c_double = 0.;
    let mut ScaleFactor: ::core::ffi::c_double = 0.;
    let mut max_diff: ::core::ffi::c_double = 0.;
    let mut xd1: ::core::ffi::c_double = 0.;
    let mut yd1: ::core::ffi::c_double = 0.;
    let mut zd1: ::core::ffi::c_double = 0.;
    let mut fx1: ::core::ffi::c_double = 0.;
    let mut fy1: ::core::ffi::c_double = 0.;
    let mut fz1: ::core::ffi::c_double = 0.;
    let mut fx2: ::core::ffi::c_double = 0.;
    let mut fy2: ::core::ffi::c_double = 0.;
    let mut fz2: ::core::ffi::c_double = 0.;
    let mut al: ::core::ffi::c_double = 0.0002f64;
    let mut be: ::core::ffi::c_double = 0.000000001f64;
    let mut Vec1: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Vec2: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut dFdA: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut dFdB: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    Nd1 = 2 as ::core::ffi::c_int;
    Nrank = Nd1 * Nd1 * Nd1;
    Ng1 = 12 as ::core::ffi::c_int;
    lambdaF = 1.0f64;
    lambdaG = 0.0f64;
    xmin = 0.0f64;
    xmax = 12.0f64;
    dx = (xmax - xmin) / (Nd1 - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    dx1 = (xmax - xmin) / (Ng1 - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    Vec1 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Nrank as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3543: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7300: {
                let fresh0 = &raw mut *Vec1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7302: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7306: {
                            let fresh1 = &raw mut *(*Vec1.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7308: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7312: {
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
    'port_c_scope_3545: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7191: {
                let fresh3 = &raw mut *Vec2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7193: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7197: {
                            let fresh4 = &raw mut *(*Vec2.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7199: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7203: {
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
    'port_c_scope_3547: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_7082: {
                let fresh6 = &raw mut *dFdA.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7084: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_7088: {
                            let fresh7 = &raw mut *(*dFdA.offset(i as isize)).offset(j as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7090: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_7094: {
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
    'port_c_scope_3549: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_6972: {
                let fresh9 = &raw mut *dFdB.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_6974: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_6978: {
                            let fresh10 = &raw mut *(*dFdB.offset(i as isize)).offset(j as isize);
                            *fresh10 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_6980: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_6984: {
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
        'port_c_scope_6157: {
            I = 0 as ::core::ffi::c_int;
            'port_c_scope_6684: {
                i = 0 as ::core::ffi::c_int;
                while i < Nd1 {
                    'port_c_scope_6688: {
                        ai = xmin + i as ::core::ffi::c_double * dx;
                        'port_c_scope_6690: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Nd1 {
                                'port_c_scope_6694: {
                                    aj = xmin + j as ::core::ffi::c_double * dx;
                                    'port_c_scope_6696: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Nd1 {
                                            'port_c_scope_6700: {
                                                ak = xmin + k as ::core::ffi::c_double * dx;
                                                'port_c_scope_6702: {
                                                    i1 = 0 as ::core::ffi::c_int;
                                                    while i1 < Ng1 {
                                                        'port_c_scope_6709: {
                                                            x = xmin
                                                                + i1 as ::core::ffi::c_double * dx1;
                                                            x2 = -(x - ai) * (x - ai);
                                                            'port_c_scope_6712: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < Ng1 {
                                                                    'port_c_scope_6716: {
                                                                        y = xmin + j1
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        y2 = -(y - aj) * (y - aj);
                                                                        'port_c_scope_6719: {
                                                                            k1 = 0 as ::core::ffi::c_int;
                                                                            while k1 < Ng1 {
                                                                                'port_c_scope_6723: {
                                                                                    z = xmin + k1 as ::core::ffi::c_double * dx1;
                                                                                    z2 = -(z - ak)
                                                                                        * (z - ak);
                                                                                    *(*(*(*Vec1.offset(I as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize) = exp(0.06f64 * (x2 + y2 + z2));
                                                                                    *(*(*(*Vec2.offset(I as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize) = *(*(*(*Vec1.offset(I as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize);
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
    } else {
        'port_c_scope_6158: {
            I = 0 as ::core::ffi::c_int;
            'port_c_scope_6160: {
                i = 0 as ::core::ffi::c_int;
                while i < Nd1 {
                    'port_c_scope_6164: {
                        'port_c_scope_6165: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Nd1 {
                                'port_c_scope_6169: {
                                    'port_c_scope_6170: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Nd1 {
                                            'port_c_scope_6174: {
                                                'port_c_scope_6175: {
                                                    i1 = 0 as ::core::ffi::c_int;
                                                    while i1 < Ng1 {
                                                        'port_c_scope_6182: {
                                                            x = xmin
                                                                + i1 as ::core::ffi::c_double * dx1;
                                                            if i == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_6524: {
                                                                    fx1 = exp(-0.1f64 * x);
                                                                    fx2 = exp(-0.1f64 * x);
                                                                }
                                                            } else if i == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_6527: {
                                                                    fx1 = exp(-1.0f64 * x);
                                                                    fx2 = exp(-1.0f64 * x);
                                                                }
                                                            } else if i == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_6530: {
                                                                    fx1 = exp(-3.0f64 * x);
                                                                    fx2 = exp(-3.0f64 * x);
                                                                }
                                                            } else if i == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_6533: {
                                                                    fx1 = exp(-4.0f64 * x);
                                                                    fx2 = exp(-4.0f64 * x);
                                                                }
                                                            }
                                                            'port_c_scope_6185: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < Ng1 {
                                                                    'port_c_scope_6189: {
                                                                        y = xmin + j1
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        if j == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6392: {
                                                                                fy1 = exp(
                                                                                    -0.1f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -0.1f64 * y
                                                                                );
                                                                            }
                                                                        } else if j == 1
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6395: {
                                                                                fy1 = exp(
                                                                                    -1.0f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -1.0f64 * y
                                                                                );
                                                                            }
                                                                        } else if j == 2
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6398: {
                                                                                fy1 = exp(
                                                                                    -3.0f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -3.0f64 * y
                                                                                );
                                                                            }
                                                                        } else if j == 3
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_6401: {
                                                                                fy1 = exp(
                                                                                    -4.0f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -4.0f64 * y
                                                                                );
                                                                            }
                                                                        }
                                                                        'port_c_scope_6192: {
                                                                            k1 = 0 as ::core::ffi::c_int;
                                                                            while k1 < Ng1 {
                                                                                'port_c_scope_6196: {
                                                                                    z = xmin + k1 as ::core::ffi::c_double * dx1;
                                                                                    if k == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6260: {
                                                                                            fz1 = exp(-0.0f64 * z);
                                                                                            fz2 = exp(-0.1f64 * z);
                                                                                        }
                                                                                    } else if k == 1 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6263: {
                                                                                            fz1 = exp(-1.0f64 * z);
                                                                                            fz2 = exp(-1.0f64 * z);
                                                                                        }
                                                                                    } else if k == 2 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6266: {
                                                                                            fz1 = exp(-3.0f64 * z);
                                                                                            fz2 = exp(-3.0f64 * z);
                                                                                        }
                                                                                    } else if k == 3 as ::core::ffi::c_int {
                                                                                        'port_c_scope_6269: {
                                                                                            fz1 = exp(-4.0f64 * z);
                                                                                            fz2 = exp(-4.0f64 * z);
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
        'port_c_scope_3666: {
            F = 0.0f64;
            max_diff = -1.0f64;
            'port_c_scope_3680: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 < Ng1 {
                    'port_c_scope_5840: {
                        x1 = xmin + i1 as ::core::ffi::c_double * dx1;
                        'port_c_scope_5842: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 {
                                'port_c_scope_5846: {
                                    y1 = xmin + j1 as ::core::ffi::c_double * dx1;
                                    'port_c_scope_5848: {
                                        k1 = 0 as ::core::ffi::c_int;
                                        while k1 < Ng1 {
                                            'port_c_scope_5852: {
                                                z1 = xmin + k1 as ::core::ffi::c_double * dx1;
                                                'port_c_scope_5854: {
                                                    i2 = 0 as ::core::ffi::c_int;
                                                    while i2 < Ng1 {
                                                        'port_c_scope_5858: {
                                                            x2 = xmin
                                                                + i2 as ::core::ffi::c_double * dx1;
                                                            xd = x1 + x2;
                                                            'port_c_scope_5861: {
                                                                j2 = 0 as ::core::ffi::c_int;
                                                                while j2 < Ng1 {
                                                                    'port_c_scope_5865: {
                                                                        y2 = xmin + j2
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        yd = y1 + y2;
                                                                        'port_c_scope_5868: {
                                                                            k2 = 0 as ::core::ffi::c_int;
                                                                            while k2 < Ng1 {
                                                                                'port_c_scope_5872: {
                                                                                    z2 = xmin + k2 as ::core::ffi::c_double * dx1;
                                                                                    zd = z1 + z2;
                                                                                    tensor = 0.0f64;
                                                                                    'port_c_scope_5876: {
                                                                                        I = 0 as ::core::ffi::c_int;
                                                                                        while I
                                                                                            < Nrank
                                                                                        {
                                                                                            'port_c_scope_5953: {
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
                                                                                        'port_c_scope_5891: {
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
            'port_c_scope_3681: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_5438: {
                        'port_c_scope_5439: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_5443: {
                                    x1 = xmin + i1 as ::core::ffi::c_double * dx1;
                                    'port_c_scope_5445: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5449: {
                                                y1 = xmin + j1 as ::core::ffi::c_double * dx1;
                                                'port_c_scope_5451: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5455: {
                                                            z1 = xmin
                                                                + k1 as ::core::ffi::c_double * dx1;
                                                            sumA = 0.0f64;
                                                            sumB = 0.0f64;
                                                            'port_c_scope_5459: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 < Ng1 {
                                                                    'port_c_scope_5514: {
                                                                        x2 = xmin + i2
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        xd = x1 + x2;
                                                                        'port_c_scope_5517: {
                                                                            j2 = 0 as ::core::ffi::c_int;
                                                                            while j2 < Ng1 {
                                                                                'port_c_scope_5521: {
                                                                                    y2 = xmin + j2 as ::core::ffi::c_double * dx1;
                                                                                    yd = y1 + y2;
                                                                                    'port_c_scope_5524: {
                                                                                        k2 = 0 as ::core::ffi::c_int;
                                                                                        while k2
                                                                                            < Ng1
                                                                                        {
                                                                                            'port_c_scope_5528: {
                                                                                                z2 = xmin + k2 as ::core::ffi::c_double * dx1;
                                                                                                zd = z1 + z2;
                                                                                                tensor = 0.0f64;
                                                                                                'port_c_scope_5532: {
                                                                                                    J = 0 as ::core::ffi::c_int;
                                                                                                    while J < Nrank {
                                                                                                        'port_c_scope_5627: {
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
                                                                                                n += 1;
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
            'port_c_scope_3683: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_4978: {
                        'port_c_scope_4979: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5280: {
                                    'port_c_scope_5281: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5285: {
                                                'port_c_scope_5286: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5290: {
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
                        'port_c_scope_4980: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5133: {
                                    'port_c_scope_5134: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_5138: {
                                                'port_c_scope_5139: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5143: {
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
                        'port_c_scope_4981: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_4985: {
                                    'port_c_scope_4986: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_4990: {
                                                'port_c_scope_4991: {
                                                    j1 = 0 as ::core::ffi::c_int;
                                                    while j1 < Ng1 {
                                                        'port_c_scope_4995: {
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
            'port_c_scope_3684: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_3948: {
                        'port_c_scope_3949: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_4799: {
                                    'port_c_scope_4800: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4804: {
                                                'port_c_scope_4805: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4809: {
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
                        'port_c_scope_3950: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4633: {
                                    'port_c_scope_4634: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4638: {
                                                'port_c_scope_4639: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4643: {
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
                        'port_c_scope_3951: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4462: {
                                    'port_c_scope_4463: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                            'port_c_scope_4467: {
                                                'port_c_scope_4468: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4472: {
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
                        'port_c_scope_3952: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4296: {
                                    'port_c_scope_4297: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4301: {
                                                'port_c_scope_4302: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4306: {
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
                        'port_c_scope_3953: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4125: {
                                    'port_c_scope_4126: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4130: {
                                                'port_c_scope_4131: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_4135: {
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
                        'port_c_scope_3954: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_3958: {
                                    'port_c_scope_3959: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_3963: {
                                                'port_c_scope_3964: {
                                                    k1 = 1 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_3968: {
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
            'port_c_scope_3685: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_3806: {
                        m = 0 as ::core::ffi::c_int;
                        'port_c_scope_3808: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_3812: {
                                    'port_c_scope_3813: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_3817: {
                                                'port_c_scope_3818: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_3822: {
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
                ScaleFactor = 0.0350f64;
            } else if F < 7000.0f64 {
                ScaleFactor = 0.050f64;
            } else if F < 1000.0f64 {
                ScaleFactor = 0.10f64;
            } else if F < 500.0f64 {
                ScaleFactor = 0.20f64;
            } else if F < 100.0f64 {
                ScaleFactor = 0.40f64;
            } else if F < 10.0f64 {
                ScaleFactor = 0.90f64;
            }
            r#loop += 1;
            if F < 1.0e-7f64 {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && r#loop < 100000 as ::core::ffi::c_int) {
            break;
        }
    }
    I = 4 as ::core::ffi::c_int;
    'port_c_scope_3556: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < Ng1 {
            'port_c_scope_3566: {
                'port_c_scope_3567: {
                    j1 = 0 as ::core::ffi::c_int;
                    while j1 < Ng1 {
                        'port_c_scope_3571: {
                            'port_c_scope_3572: {
                                k1 = 0 as ::core::ffi::c_int;
                                while k1 < Ng1 {
                                    'port_c_scope_3576: {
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
