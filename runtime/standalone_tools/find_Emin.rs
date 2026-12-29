// Original source: source/find_Emin.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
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
pub unsafe fn main() -> ::core::ffi::c_int {
    static mut n: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut Emin: ::core::ffi::c_double = 0.;
    static mut sum: ::core::ffi::c_double = 0.;
    n = 400 as ::core::ffi::c_int;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3853: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_4047: {
                let fresh0 = &raw mut *a.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_3854: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_3982: {
                'port_c_scope_3983: {
                    j = i;
                    while j <= n {
                        'port_c_scope_3987: {
                            *(*a.offset(i as isize)).offset(j as isize) =
                                i as ::core::ffi::c_double + j as ::core::ffi::c_double;
                            *(*a.offset(j as isize)).offset(i as isize) =
                                *(*a.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    sum = 0.0f64;
    'port_c_scope_3856: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_3937: {
                'port_c_scope_3938: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_3942: {
                            sum += fabs(*(*a.offset(i as isize)).offset(j as isize));
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    printf(
        b"sum=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
    );
    printf(
        b"Emin=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Emin,
    );
    Emin = find_Emin(n, a);
    printf(
        b"Emin=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Emin,
    );
    'port_c_scope_3861: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_3873: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    return 0;
}
unsafe extern "C" fn find_Emin(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut num: ::core::ffi::c_int = 0;
    static mut rl: ::core::ffi::c_int = 0;
    static mut rlnum: ::core::ffi::c_int = 0;
    static mut v0: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut v1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut v2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut tmp: ::core::ffi::c_double = 0.;
    static mut tmp0: ::core::ffi::c_double = 0.;
    static mut tmp1: ::core::ffi::c_double = 0.;
    static mut e0: ::core::ffi::c_double = 0.;
    static mut e1: ::core::ffi::c_double = 0.;
    static mut al: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut be: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut shiftE: ::core::ffi::c_double = 5.0f64;
    static mut diff: ::core::ffi::c_double = 1.0e-5f64;
    static mut rlmax: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
    static mut nummax: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    v0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    v1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    v2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    al = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    be = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp = 1.0f64 / sqrt(n as ::core::ffi::c_double);
    'port_c_scope_3077: {
        i = 0 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_3714: {
                *v0.offset(i as isize) = 0.0f64;
                *v1.offset(i as isize) = tmp;
                *v2.offset(i as isize) = 0.0f64;
                *al.offset(i as isize) = 0.0f64;
                *be.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    if n < rlmax {
        rlnum = n - 1 as ::core::ffi::c_int;
    } else {
        rlnum = rlmax;
    }
    'port_c_scope_3079: {
        rl = 1 as ::core::ffi::c_int;
        while rl <= rlnum {
            'port_c_scope_3414: {
                'port_c_scope_3415: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_3628: {
                            tmp = 0.0f64;
                            'port_c_scope_3630: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_3643: {
                                        tmp += *(*a.offset(i as isize)).offset(j as isize)
                                            * *v1.offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                            *v2.offset(i as isize) = tmp;
                        }
                        i += 1;
                    }
                }
                tmp0 = 0.0f64;
                'port_c_scope_3417: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_3597: {
                            tmp0 += *v1.offset(i as isize) * *v2.offset(i as isize);
                        }
                        i += 1;
                    }
                }
                *al.offset(rl as isize) = tmp0;
                tmp0 = *be.offset(rl as isize);
                tmp1 = *al.offset(rl as isize);
                'port_c_scope_3421: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_3527: {
                            *v2.offset(i as isize) = *v2.offset(i as isize)
                                - tmp0 * *v0.offset(i as isize)
                                - tmp1 * *v1.offset(i as isize);
                        }
                        i += 1;
                    }
                }
                tmp0 = 0.0f64;
                'port_c_scope_3423: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_3496: {
                            tmp0 += *v2.offset(i as isize) * *v2.offset(i as isize);
                        }
                        i += 1;
                    }
                }
                *be.offset((rl + 1 as ::core::ffi::c_int) as isize) = sqrt(tmp0);
                tmp0 = *be.offset((rl + 1 as ::core::ffi::c_int) as isize);
                'port_c_scope_3426: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_3430: {
                            *v0.offset(i as isize) = *v1.offset(i as isize);
                            *v1.offset(i as isize) = *v2.offset(i as isize) / tmp0;
                        }
                        i += 1;
                    }
                }
            }
            rl += 1;
        }
    }
    'port_c_scope_3080: {
        i = 1 as ::core::ffi::c_int;
        while i <= rlnum {
            *al.offset(i as isize) -= shiftE;
            i += 1;
        }
    }
    'port_c_scope_3081: {
        i = 0 as ::core::ffi::c_int;
        while i <= n {
            *v1.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    *v1.offset(1 as ::core::ffi::c_int as isize) = 1.0f64;
    e0 = 1.0e+100f64;
    po = 0 as ::core::ffi::c_int;
    num = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_3139: {
            num += 1;
            'port_c_scope_3155: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3291: {
                        *v2.offset(i as isize) = *be.offset(i as isize)
                            * *v1.offset((i - 1 as ::core::ffi::c_int) as isize)
                            + *al.offset(i as isize) * *v1.offset(i as isize)
                            + ::core::ptr::read_volatile(
                                be.wrapping_offset((i + 1 as ::core::ffi::c_int) as isize),
                            ) * ::core::ptr::read_volatile(
                                v1.wrapping_offset((i + 1 as ::core::ffi::c_int) as isize),
                            );
                    }
                    i += 1;
                }
            }
            e1 = 0.0f64;
            'port_c_scope_3157: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3260: {
                        e1 += *v1.offset(i as isize) * *v2.offset(i as isize);
                    }
                    i += 1;
                }
            }
            if fabs(e1 - e0) < diff {
                po = 1 as ::core::ffi::c_int;
            } else {
                e0 = e1;
            }
            tmp = 0.0f64;
            'port_c_scope_3160: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3206: {
                        tmp += *v2.offset(i as isize) * *v2.offset(i as isize);
                    }
                    i += 1;
                }
            }
            tmp = 1.0f64 / sqrt(tmp);
            'port_c_scope_3162: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3166: {
                        *v1.offset(i as isize) = tmp * *v2.offset(i as isize);
                    }
                    i += 1;
                }
            }
        }
        if !(po == 0 as ::core::ffi::c_int && num < nummax) {
            break;
        }
    }
    free(v0 as *mut ::core::ffi::c_void);
    free(v1 as *mut ::core::ffi::c_void);
    free(v2 as *mut ::core::ffi::c_void);
    free(al as *mut ::core::ffi::c_void);
    free(be as *mut ::core::ffi::c_void);
    e1 += shiftE;
    return e1;
}
unsafe extern "C" fn rnd(mut width: ::core::ffi::c_double) -> ::core::ffi::c_double {
    static mut result: ::core::ffi::c_double = 0.;
    result = rand() as ::core::ffi::c_double;
    while width < result {
        'port_c_scope_3038: {
            result = result / 2.0f64;
        }
    }
    result = result - width * 0.75f64;
    return result;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
