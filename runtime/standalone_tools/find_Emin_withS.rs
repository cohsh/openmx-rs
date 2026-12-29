// Original source: source/find_Emin_withS.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
#[allow(unreachable_code)]
pub unsafe fn main() -> ::core::ffi::c_int {
    static mut n: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut s: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut Emin: ::core::ffi::c_double = 0.;
    n = 10 as ::core::ffi::c_int;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3696: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 3 as ::core::ffi::c_int {
            'port_c_scope_4064: {
                let fresh0 = &raw mut *a.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    s = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3698: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 3 as ::core::ffi::c_int {
            'port_c_scope_4016: {
                let fresh1 = &raw mut *s.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_3699: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_3965: {
                'port_c_scope_3966: {
                    j = i;
                    while j <= n {
                        'port_c_scope_3970: {
                            *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*s.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*a.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1.0f64;
    *(*a.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1.0f64;
    *(*a.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1.0f64;
    *(*a.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -1.0f64;
    *(*a.offset(2 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        0.5f64;
    *(*a.offset(3 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.5f64;
    *(*a.offset(3 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        -0.5f64;
    *(*s.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1.0f64;
    *(*s.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.1f64;
    *(*s.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.1f64;
    *(*s.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1.0f64;
    *(*s.offset(2 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        0.2f64;
    *(*s.offset(3 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        0.2f64;
    *(*s.offset(3 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        1.0f64;
    Emin = find_Emin(3 as ::core::ffi::c_int, a, s);
    printf(
        b"Emin=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Emin,
    );
    exit(0 as ::core::ffi::c_int);
    Emin = find_Emin(n, a, s);
    printf(
        b"Emin=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Emin,
    );
    i = 0 as ::core::ffi::c_int;
    while i < n + 3 as ::core::ffi::c_int {
        free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(a as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_int;
    while i < n + 3 as ::core::ffi::c_int {
        free(*s.offset(i as isize) as *mut ::core::ffi::c_void);
        i += 1;
    }
    free(s as *mut ::core::ffi::c_void);
    return 0;
}
unsafe extern "C" fn find_Emin(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut s: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut k1: ::core::ffi::c_int = 0;
    static mut k2: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut num: ::core::ffi::c_int = 0;
    static mut v1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut v2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut tmp: ::core::ffi::c_double = 0.;
    static mut e0: ::core::ffi::c_double = 0.;
    static mut e1: ::core::ffi::c_double = 0.;
    static mut diff: ::core::ffi::c_double = 1.0e-10f64;
    static mut nummax: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
    v1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    v2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 3 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp = 1.0f64 / sqrt(n as ::core::ffi::c_double);
    'port_c_scope_3072: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            *v1.offset(i as isize) = tmp;
            i += 1;
        }
    }
    'port_c_scope_3073: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_3572: {
                tmp = 0.0f64;
                'port_c_scope_3574: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= n {
                        tmp += *(*s.offset(i as isize)).offset(j as isize) * *v1.offset(j as isize);
                        j += 1;
                    }
                }
                *v2.offset(i as isize) = tmp;
            }
            i += 1;
        }
    }
    tmp = 0.0f64;
    'port_c_scope_3075: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            tmp += *v1.offset(i as isize) * *v2.offset(i as isize);
            i += 1;
        }
    }
    tmp = 1.0f64 / sqrt(fabs(tmp));
    'port_c_scope_3077: {
        i = 1 as ::core::ffi::c_int;
        while i <= n {
            *v1.offset(i as isize) = *v1.offset(i as isize) * tmp;
            i += 1;
        }
    }
    e0 = 1.0e+100f64;
    e1 = 0.0f64;
    po = 0 as ::core::ffi::c_int;
    num = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_3104: {
            num += 1;
            'port_c_scope_3120: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3417: {
                        tmp = 0.0f64;
                        'port_c_scope_3419: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                tmp += (*(*a.offset(i as isize)).offset(j as isize)
                                    - e1 * *(*s.offset(i as isize)).offset(j as isize))
                                    * *v1.offset(j as isize);
                                j += 1;
                            }
                        }
                        *v2.offset(i as isize) = tmp;
                    }
                    i += 1;
                }
            }
            'port_c_scope_3121: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    *v1.offset(i as isize) -= 0.05f64 * *v2.offset(i as isize);
                    i += 1;
                }
            }
            'port_c_scope_3122: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3334: {
                        tmp = 0.0f64;
                        'port_c_scope_3336: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                tmp += *(*s.offset(i as isize)).offset(j as isize)
                                    * *v1.offset(j as isize);
                                j += 1;
                            }
                        }
                        *v2.offset(i as isize) = tmp;
                    }
                    i += 1;
                }
            }
            tmp = 0.0f64;
            'port_c_scope_3124: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    tmp += *v1.offset(i as isize) * *v2.offset(i as isize);
                    i += 1;
                }
            }
            tmp = 1.0f64 / sqrt(fabs(tmp));
            'port_c_scope_3126: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    *v1.offset(i as isize) = *v1.offset(i as isize) * tmp;
                    i += 1;
                }
            }
            'port_c_scope_3127: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_3207: {
                        tmp = 0.0f64;
                        'port_c_scope_3209: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= n {
                                tmp += *(*a.offset(i as isize)).offset(j as isize)
                                    * *v1.offset(j as isize);
                                j += 1;
                            }
                        }
                        *v2.offset(i as isize) = tmp;
                    }
                    i += 1;
                }
            }
            tmp = 0.0f64;
            'port_c_scope_3129: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    tmp += *v1.offset(i as isize) * *v2.offset(i as isize);
                    i += 1;
                }
            }
            e1 = tmp;
            if fabs(e1 - e0) < diff {
                po = 1 as ::core::ffi::c_int;
            } else {
                e0 = e1;
            }
            printf(
                b"num=%5d  e1=%18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                num,
                e1,
            );
        }
        if !(po == 0 as ::core::ffi::c_int && num < nummax) {
            break;
        }
    }
    free(v1 as *mut ::core::ffi::c_void);
    free(v2 as *mut ::core::ffi::c_void);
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
