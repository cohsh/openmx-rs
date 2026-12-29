// Original source: source/ker_cp_decomp2.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    Nrank = 4 as ::core::ffi::c_int;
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
    'port_c_scope_3548: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_8364: {
                let fresh0 = &raw mut *Vec1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8366: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_8370: {
                            let fresh1 = &raw mut *(*Vec1.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8372: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_8376: {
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
    'port_c_scope_3550: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_8255: {
                let fresh3 = &raw mut *Vec2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8257: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_8261: {
                            let fresh4 = &raw mut *(*Vec2.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8263: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_8267: {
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
    'port_c_scope_3552: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_8146: {
                let fresh6 = &raw mut *dFdA.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8148: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_8152: {
                            let fresh7 = &raw mut *(*dFdA.offset(i as isize)).offset(j as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8154: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_8158: {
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
    'port_c_scope_3554: {
        i = 0 as ::core::ffi::c_int;
        while i < Nrank {
            'port_c_scope_8036: {
                let fresh9 = &raw mut *dFdB.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ng1 as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8038: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ng1 {
                        'port_c_scope_8042: {
                            let fresh10 = &raw mut *(*dFdB.offset(i as isize)).offset(j as isize);
                            *fresh10 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Ng1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8044: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ng1 {
                                    'port_c_scope_8048: {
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
        'port_c_scope_6162: {
            I = 0 as ::core::ffi::c_int;
            'port_c_scope_7516: {
                i = 0 as ::core::ffi::c_int;
                while i < Nd1 {
                    'port_c_scope_7520: {
                        'port_c_scope_7521: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Nd1 {
                                'port_c_scope_7525: {
                                    'port_c_scope_7526: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Nd1 {
                                            'port_c_scope_7530: {
                                                'port_c_scope_7531: {
                                                    i1 = 0 as ::core::ffi::c_int;
                                                    while i1 < Ng1 {
                                                        'port_c_scope_7538: {
                                                            x = xmin
                                                                + i1 as ::core::ffi::c_double * dx1;
                                                            if i == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_7872: {
                                                                    fx1 = exp(-0.1f64 * x);
                                                                    fx2 = exp(-0.1f64 * x);
                                                                }
                                                            } else if i == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_7875: {
                                                                    fx1 = exp(-0.6f64 * x);
                                                                    fx2 = exp(-0.6f64 * x);
                                                                }
                                                            } else if i == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_7878: {
                                                                    fx1 = exp(-2.0f64 * x);
                                                                    fx2 = exp(-3.0f64 * x);
                                                                }
                                                            } else if i == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_7881: {
                                                                    fx1 = exp(-8.0f64 * x);
                                                                    fx2 = exp(-8.0f64 * x);
                                                                }
                                                            }
                                                            'port_c_scope_7541: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < Ng1 {
                                                                    'port_c_scope_7545: {
                                                                        y = xmin + j1
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        if j == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_7741: {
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
                                                                            'port_c_scope_7744: {
                                                                                fy1 = exp(
                                                                                    -0.6f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -0.6f64 * y
                                                                                );
                                                                            }
                                                                        } else if j == 2
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_7747: {
                                                                                fy1 = exp(
                                                                                    -2.0f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -3.0f64 * y
                                                                                );
                                                                            }
                                                                        } else if j == 3
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_7750: {
                                                                                fy1 = exp(
                                                                                    -8.0f64 * y
                                                                                );
                                                                                fy2 = exp(
                                                                                    -8.0f64 * y
                                                                                );
                                                                            }
                                                                        }
                                                                        'port_c_scope_7548: {
                                                                            k1 = 0 as ::core::ffi::c_int;
                                                                            while k1 < Ng1 {
                                                                                'port_c_scope_7552: {
                                                                                    z = xmin + k1 as ::core::ffi::c_double * dx1;
                                                                                    if k == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_7610: {
                                                                                            fz1 = exp(-0.1f64 * z);
                                                                                            fz2 = exp(-0.1f64 * z);
                                                                                        }
                                                                                    } else if k == 1 as ::core::ffi::c_int {
                                                                                        'port_c_scope_7613: {
                                                                                            fz1 = exp(-0.6f64 * z);
                                                                                            fz2 = exp(-0.6f64 * z);
                                                                                        }
                                                                                    } else if k == 2 as ::core::ffi::c_int {
                                                                                        'port_c_scope_7616: {
                                                                                            fz1 = exp(-2.0f64 * z);
                                                                                            fz2 = exp(-3.0f64 * z);
                                                                                        }
                                                                                    } else if k == 3 as ::core::ffi::c_int {
                                                                                        'port_c_scope_7619: {
                                                                                            fz1 = exp(-8.0f64 * z);
                                                                                            fz2 = exp(-8.0f64 * z);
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
    } else if 1 as ::core::ffi::c_int != 0 {
        'port_c_scope_6165: {
            'port_c_scope_6860: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_6864: {
                        'port_c_scope_6865: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_6869: {
                                    x = xmin + i1 as ::core::ffi::c_double * dx1;
                                    if I == 0 as ::core::ffi::c_int {
                                        'port_c_scope_7317: {
                                            fx1 = exp(-0.01f64 * x * x);
                                            fx2 = exp(-0.01f64 * x * x);
                                        }
                                    } else if I == 1 as ::core::ffi::c_int {
                                        'port_c_scope_7320: {
                                            fx1 = exp(-0.2f64 * x * x);
                                            fx2 = exp(-0.2f64 * x * x);
                                        }
                                    } else if I == 2 as ::core::ffi::c_int {
                                        'port_c_scope_7323: {
                                            fx1 = exp(-2.0f64 * x * x);
                                            fx2 = exp(-2.0f64 * x * x);
                                        }
                                    } else if I == 3 as ::core::ffi::c_int {
                                        'port_c_scope_7326: {
                                            fx1 = exp(-8.0f64 * x * x);
                                            fx2 = exp(-8.0f64 * x * x);
                                        }
                                    } else if I == 4 as ::core::ffi::c_int {
                                        'port_c_scope_7329: {
                                            fx1 = exp(-12.0f64 * x * x);
                                            fx2 = exp(-12.0f64 * x * x);
                                        }
                                    }
                                    'port_c_scope_6872: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_6876: {
                                                y = xmin + j1 as ::core::ffi::c_double * dx1;
                                                if I == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_7129: {
                                                        fy1 = exp(-0.01f64 * y * y);
                                                        fy2 = exp(-0.01f64 * y * y);
                                                    }
                                                } else if I == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_7132: {
                                                        fy1 = exp(-0.2f64 * y * y);
                                                        fy2 = exp(-0.2f64 * y * y);
                                                    }
                                                } else if I == 2 as ::core::ffi::c_int {
                                                    'port_c_scope_7135: {
                                                        fy1 = exp(-2.0f64 * y * y);
                                                        fy2 = exp(-2.0f64 * y * y);
                                                    }
                                                } else if I == 3 as ::core::ffi::c_int {
                                                    'port_c_scope_7138: {
                                                        fy1 = exp(-8.0f64 * y * y);
                                                        fy2 = exp(-8.0f64 * y * y);
                                                    }
                                                } else if I == 4 as ::core::ffi::c_int {
                                                    'port_c_scope_7141: {
                                                        fy1 = exp(-12.0f64 * y * y);
                                                        fy2 = exp(-12.0f64 * y * y);
                                                    }
                                                }
                                                'port_c_scope_6879: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_6883: {
                                                            z = xmin
                                                                + k1 as ::core::ffi::c_double * dx1;
                                                            if I == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_6941: {
                                                                    fz1 = exp(-0.01f64 * z * z);
                                                                    fz2 = exp(-0.01f64 * z * z);
                                                                }
                                                            } else if I == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_6944: {
                                                                    fz1 = exp(-0.2f64 * z * z);
                                                                    fz2 = exp(-0.2f64 * z * z);
                                                                }
                                                            } else if I == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_6947: {
                                                                    fz1 = exp(-2.0f64 * z * z);
                                                                    fz2 = exp(-2.0f64 * z * z);
                                                                }
                                                            } else if I == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_6950: {
                                                                    fz1 = exp(-8.0f64 * z * z);
                                                                    fz2 = exp(-8.0f64 * z * z);
                                                                }
                                                            } else if I == 4 as ::core::ffi::c_int {
                                                                'port_c_scope_6953: {
                                                                    fz1 = exp(-12.0f64 * z * z);
                                                                    fz2 = exp(-12.0f64 * z * z);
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
    } else if 0 as ::core::ffi::c_int != 0 {
        'port_c_scope_6168: {
            'port_c_scope_6169: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_6173: {
                        'port_c_scope_6174: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_6178: {
                                    x2 = xmin2 + i1 as ::core::ffi::c_double * dx2;
                                    x = x2 * x2;
                                    if I == 0 as ::core::ffi::c_int {
                                        'port_c_scope_6653: {
                                            fx1 = exp(-0.01f64 * x * x);
                                            fx2 = exp(-0.01f64 * x * x);
                                        }
                                    } else if I == 1 as ::core::ffi::c_int {
                                        'port_c_scope_6656: {
                                            fx1 = exp(-0.2f64 * x * x);
                                            fx2 = exp(-0.2f64 * x * x);
                                        }
                                    } else if I == 2 as ::core::ffi::c_int {
                                        'port_c_scope_6659: {
                                            fx1 = exp(-2.0f64 * x * x);
                                            fx2 = exp(-2.0f64 * x * x);
                                        }
                                    } else if I == 3 as ::core::ffi::c_int {
                                        'port_c_scope_6662: {
                                            fx1 = exp(-8.0f64 * x * x);
                                            fx2 = exp(-8.0f64 * x * x);
                                        }
                                    } else if I == 4 as ::core::ffi::c_int {
                                        'port_c_scope_6665: {
                                            fx1 = exp(-12.0f64 * x * x);
                                            fx2 = exp(-12.0f64 * x * x);
                                        }
                                    }
                                    'port_c_scope_6182: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_6186: {
                                                y2 = xmin2 + j1 as ::core::ffi::c_double * dx2;
                                                y = y2 * y2;
                                                if I == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_6457: {
                                                        fy1 = exp(-0.01f64 * y * y);
                                                        fy2 = exp(-0.01f64 * y * y);
                                                    }
                                                } else if I == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_6460: {
                                                        fy1 = exp(-0.2f64 * y * y);
                                                        fy2 = exp(-0.2f64 * y * y);
                                                    }
                                                } else if I == 2 as ::core::ffi::c_int {
                                                    'port_c_scope_6463: {
                                                        fy1 = exp(-2.0f64 * y * y);
                                                        fy2 = exp(-2.0f64 * y * y);
                                                    }
                                                } else if I == 3 as ::core::ffi::c_int {
                                                    'port_c_scope_6466: {
                                                        fy1 = exp(-8.0f64 * y * y);
                                                        fy2 = exp(-8.0f64 * y * y);
                                                    }
                                                } else if I == 4 as ::core::ffi::c_int {
                                                    'port_c_scope_6469: {
                                                        fy1 = exp(-12.0f64 * y * y);
                                                        fy2 = exp(-12.0f64 * y * y);
                                                    }
                                                }
                                                'port_c_scope_6190: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_6194: {
                                                            z2 = xmin2
                                                                + k1 as ::core::ffi::c_double * dx2;
                                                            z = z2 * z2;
                                                            if I == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_6259: {
                                                                    fz1 = exp(-0.01f64 * z * z);
                                                                    fz2 = exp(-0.01f64 * z * z);
                                                                }
                                                            } else if I == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_6262: {
                                                                    fz1 = exp(-0.2f64 * z * z);
                                                                    fz2 = exp(-0.2f64 * z * z);
                                                                }
                                                            } else if I == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_6265: {
                                                                    fz1 = exp(-2.0f64 * z * z);
                                                                    fz2 = exp(-2.0f64 * z * z);
                                                                }
                                                            } else if I == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_6268: {
                                                                    fz1 = exp(-8.0f64 * z * z);
                                                                    fz2 = exp(-8.0f64 * z * z);
                                                                }
                                                            } else if I == 4 as ::core::ffi::c_int {
                                                                'port_c_scope_6271: {
                                                                    fz1 = exp(-12.0f64 * z * z);
                                                                    fz2 = exp(-12.0f64 * z * z);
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
    }
    ScaleFactor = 1.0e-5f64;
    po = 0 as ::core::ffi::c_int;
    r#loop = 1 as ::core::ffi::c_int;
    loop {
        'port_c_scope_3671: {
            F = 0.0f64;
            max_diff = -1.0f64;
            'port_c_scope_3685: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 < Ng1 {
                    'port_c_scope_5845: {
                        x1 = xmin + i1 as ::core::ffi::c_double * dx1;
                        'port_c_scope_5847: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 {
                                'port_c_scope_5851: {
                                    y1 = xmin + j1 as ::core::ffi::c_double * dx1;
                                    'port_c_scope_5853: {
                                        k1 = 0 as ::core::ffi::c_int;
                                        while k1 < Ng1 {
                                            'port_c_scope_5857: {
                                                z1 = xmin + k1 as ::core::ffi::c_double * dx1;
                                                'port_c_scope_5859: {
                                                    i2 = 0 as ::core::ffi::c_int;
                                                    while i2 < Ng1 {
                                                        'port_c_scope_5863: {
                                                            x2 = xmin
                                                                + i2 as ::core::ffi::c_double * dx1;
                                                            xd = x1 + x2;
                                                            'port_c_scope_5866: {
                                                                j2 = 0 as ::core::ffi::c_int;
                                                                while j2 < Ng1 {
                                                                    'port_c_scope_5870: {
                                                                        y2 = xmin + j2
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        yd = y1 + y2;
                                                                        'port_c_scope_5873: {
                                                                            k2 = 0 as ::core::ffi::c_int;
                                                                            while k2 < Ng1 {
                                                                                'port_c_scope_5877: {
                                                                                    z2 = xmin + k2 as ::core::ffi::c_double * dx1;
                                                                                    zd = z1 + z2;
                                                                                    tensor = 0.0f64;
                                                                                    'port_c_scope_5881: {
                                                                                        I = 0 as ::core::ffi::c_int;
                                                                                        while I
                                                                                            < Nrank
                                                                                        {
                                                                                            'port_c_scope_5958: {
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
                                                                                        'port_c_scope_5896: {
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
            'port_c_scope_3686: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_5443: {
                        'port_c_scope_5444: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_5448: {
                                    x1 = xmin + i1 as ::core::ffi::c_double * dx1;
                                    'port_c_scope_5450: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5454: {
                                                y1 = xmin + j1 as ::core::ffi::c_double * dx1;
                                                'port_c_scope_5456: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5460: {
                                                            z1 = xmin
                                                                + k1 as ::core::ffi::c_double * dx1;
                                                            sumA = 0.0f64;
                                                            sumB = 0.0f64;
                                                            'port_c_scope_5464: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 < Ng1 {
                                                                    'port_c_scope_5519: {
                                                                        x2 = xmin + i2
                                                                            as ::core::ffi::c_double
                                                                            * dx1;
                                                                        xd = x1 + x2;
                                                                        'port_c_scope_5522: {
                                                                            j2 = 0 as ::core::ffi::c_int;
                                                                            while j2 < Ng1 {
                                                                                'port_c_scope_5526: {
                                                                                    y2 = xmin + j2 as ::core::ffi::c_double * dx1;
                                                                                    yd = y1 + y2;
                                                                                    'port_c_scope_5529: {
                                                                                        k2 = 0 as ::core::ffi::c_int;
                                                                                        while k2
                                                                                            < Ng1
                                                                                        {
                                                                                            'port_c_scope_5533: {
                                                                                                z2 = xmin + k2 as ::core::ffi::c_double * dx1;
                                                                                                zd = z1 + z2;
                                                                                                tensor = 0.0f64;
                                                                                                'port_c_scope_5537: {
                                                                                                    J = 0 as ::core::ffi::c_int;
                                                                                                    while J < Nrank {
                                                                                                        'port_c_scope_5632: {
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
            'port_c_scope_3688: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_4983: {
                        'port_c_scope_4984: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5285: {
                                    'port_c_scope_5286: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_5290: {
                                                'port_c_scope_5291: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5295: {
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
                        'port_c_scope_4985: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_5138: {
                                    'port_c_scope_5139: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_5143: {
                                                'port_c_scope_5144: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_5148: {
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
                        'port_c_scope_4986: {
                            k1 = 0 as ::core::ffi::c_int;
                            while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_4990: {
                                    'port_c_scope_4991: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < Ng1 {
                                            'port_c_scope_4995: {
                                                'port_c_scope_4996: {
                                                    j1 = 0 as ::core::ffi::c_int;
                                                    while j1 < Ng1 {
                                                        'port_c_scope_5000: {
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
            'port_c_scope_3689: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_3953: {
                        'port_c_scope_3954: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 - 1 as ::core::ffi::c_int {
                                'port_c_scope_4804: {
                                    'port_c_scope_4805: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4809: {
                                                'port_c_scope_4810: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4814: {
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
                        'port_c_scope_3955: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4638: {
                                    'port_c_scope_4639: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4643: {
                                                'port_c_scope_4644: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4648: {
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
                        'port_c_scope_3956: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4467: {
                                    'port_c_scope_4468: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 - 1 as ::core::ffi::c_int {
                                            'port_c_scope_4472: {
                                                'port_c_scope_4473: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4477: {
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
                        'port_c_scope_3957: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4301: {
                                    'port_c_scope_4302: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4306: {
                                                'port_c_scope_4307: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_4311: {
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
                        'port_c_scope_3958: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_4130: {
                                    'port_c_scope_4131: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_4135: {
                                                'port_c_scope_4136: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_4140: {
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
                        'port_c_scope_3959: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_3963: {
                                    'port_c_scope_3964: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_3968: {
                                                'port_c_scope_3969: {
                                                    k1 = 1 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_3973: {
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
            'port_c_scope_3690: {
                I = 0 as ::core::ffi::c_int;
                while I < Nrank {
                    'port_c_scope_3811: {
                        m = 0 as ::core::ffi::c_int;
                        'port_c_scope_3813: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < Ng1 {
                                'port_c_scope_3817: {
                                    'port_c_scope_3818: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1 < Ng1 {
                                            'port_c_scope_3822: {
                                                'port_c_scope_3823: {
                                                    k1 = 0 as ::core::ffi::c_int;
                                                    while k1 < Ng1 {
                                                        'port_c_scope_3827: {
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
        if !(po == 0 as ::core::ffi::c_int && r#loop < 200000 as ::core::ffi::c_int) {
            break;
        }
    }
    I = 1 as ::core::ffi::c_int;
    'port_c_scope_3561: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < Ng1 {
            'port_c_scope_3571: {
                'port_c_scope_3572: {
                    j1 = 0 as ::core::ffi::c_int;
                    while j1 < Ng1 {
                        'port_c_scope_3576: {
                            'port_c_scope_3577: {
                                k1 = 0 as ::core::ffi::c_int;
                                while k1 < Ng1 {
                                    'port_c_scope_3581: {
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
