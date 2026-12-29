// Original source: source/Bench_MatMul.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn rand() -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn dgemm_(
        transa: *mut ::core::ffi::c_char,
        transb: *mut ::core::ffi::c_char,
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        k: *mut ::core::ffi::c_int,
        alpha: *mut ::core::ffi::c_double,
        a: *mut ::core::ffi::c_double,
        lda: *mut ::core::ffi::c_int,
        b: *mut ::core::ffi::c_double,
        ldb: *mut ::core::ffi::c_int,
        beta: *mut ::core::ffi::c_double,
        c__: *mut ::core::ffi::c_double,
        ldc: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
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
pub const asize1: ::core::ffi::c_int = 520 as ::core::ffi::c_int;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut b: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut c: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut a1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3698: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_4373: {
                let fresh0 = &raw mut *a.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    b = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3700: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_4337: {
                let fresh1 = &raw mut *b.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    c = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3702: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_4301: {
                let fresh2 = &raw mut *c.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    a1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut ::core::ffi::c_double;
    b1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut ::core::ffi::c_double;
    c1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(asize1 as size_t)
            .wrapping_mul(asize1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_3706: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_3831: {
                'port_c_scope_3832: {
                    i = 0 as ::core::ffi::c_int;
                    while i < asize1 {
                        'port_c_scope_4193: {
                            'port_c_scope_4194: {
                                j = 0 as ::core::ffi::c_int;
                                while j < asize1 {
                                    'port_c_scope_4198: {
                                        *(*a.offset(i as isize)).offset(j as isize) = rnd(1.0f64);
                                        *a1.offset((j * asize1 + i) as isize) =
                                            *(*a.offset(i as isize)).offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_3833: {
                    i = 0 as ::core::ffi::c_int;
                    while i < asize1 {
                        'port_c_scope_4132: {
                            'port_c_scope_4133: {
                                j = 0 as ::core::ffi::c_int;
                                while j < asize1 {
                                    'port_c_scope_4137: {
                                        *(*b.offset(i as isize)).offset(j as isize) = rnd(1.0f64);
                                        *b1.offset((j * asize1 + i) as isize) =
                                            *(*b.offset(i as isize)).offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                dtime(&raw mut Stime);
                n = asize1;
                alpha = 1.0f64;
                beta = 0.0f64;
                dgemm_(
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                    &raw mut n,
                    &raw mut n,
                    &raw mut n,
                    &raw mut alpha,
                    a1,
                    &raw mut n,
                    b1,
                    &raw mut n,
                    &raw mut beta,
                    c1,
                    &raw mut n,
                );
                dtime(&raw mut Etime);
                printf(
                    b"time(s) 3 %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Etime - Stime,
                );
                dtime(&raw mut Stime);
                'port_c_scope_3842: {
                    i = 0 as ::core::ffi::c_int;
                    while i < asize1 {
                        'port_c_scope_3986: {
                            'port_c_scope_3987: {
                                j = 0 as ::core::ffi::c_int;
                                while j < asize1 {
                                    'port_c_scope_3991: {
                                        sum = 0.0f64;
                                        'port_c_scope_3993: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < asize1 {
                                                'port_c_scope_4010: {
                                                    sum += *(*a.offset(i as isize))
                                                        .offset(k as isize)
                                                        * *(*b.offset(j as isize))
                                                            .offset(k as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                        *(*c.offset(i as isize)).offset(j as isize) = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                dtime(&raw mut Etime);
                printf(
                    b"time(s) 1 %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Etime - Stime,
                );
                dtime(&raw mut Stime);
                'port_c_scope_3846: {
                    i = 0 as ::core::ffi::c_int;
                    while i < asize1 {
                        'port_c_scope_3872: {
                            i1 = i * asize1;
                            'port_c_scope_3874: {
                                j = 0 as ::core::ffi::c_int;
                                while j < asize1 {
                                    'port_c_scope_3878: {
                                        j1 = j * asize1;
                                        sum = 0.0f64;
                                        'port_c_scope_3881: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < asize1 {
                                                'port_c_scope_3901: {
                                                    sum += *a1.offset((i1 + k) as isize)
                                                        * *b1.offset((j1 + k) as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                        *c1.offset((j * asize1 + i) as isize) = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                dtime(&raw mut Etime);
                printf(
                    b"time(s) 2 %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Etime - Stime,
                );
            }
            l += 1;
        }
    }
    'port_c_scope_3707: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_3809: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    'port_c_scope_3709: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_3780: {
                free(*b.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b as *mut ::core::ffi::c_void);
    'port_c_scope_3711: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_3749: {
                free(*c.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(c as *mut ::core::ffi::c_void);
    free(a1 as *mut ::core::ffi::c_void);
    free(b1 as *mut ::core::ffi::c_void);
    free(c1 as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn rnd(mut width: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    result = rand() as ::core::ffi::c_double;
    while width < result {
        'port_c_scope_3663: {
            result = result / 2.0f64;
        }
    }
    result = result - width * 0.75f64;
    return result;
}
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval2 {
    pub tv_sec: ::core::ffi::c_long,
    pub tv_usec: ::core::ffi::c_long,
}
