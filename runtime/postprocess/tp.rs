// Original source: source/tp.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dlists {
    pub a: ::core::ffi::c_double,
    pub b: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dilists {
    pub a: ::core::ffi::c_double,
    pub b: ::core::ffi::c_int,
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut po: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut knum: ::core::ffi::c_int = 0;
    let mut flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut vals: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut vals2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    scanf(
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut num,
    );
    flag = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num as size_t),
    ) as *mut ::core::ffi::c_int;
    b = malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num as size_t))
        as *mut ::core::ffi::c_int;
    vals = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3534: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_4293: {
                let fresh0 = &raw mut *vals.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(12 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    vals2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3536: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_4255: {
                let fresh1 = &raw mut *vals2.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(12 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    a = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(num as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_3538: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_4188: {
                *flag.offset(i as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_4190: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 11 as ::core::ffi::c_int {
                        'port_c_scope_4194: {
                            scanf(
                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut tmp,
                            );
                            *(*vals.offset(i as isize)).offset(j as isize) = tmp;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    po = 0 as ::core::ffi::c_int;
    knum = 0 as ::core::ffi::c_int;
    'port_c_scope_3541: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_4004: {
                po = 0 as ::core::ffi::c_int;
                'port_c_scope_4006: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i {
                        'port_c_scope_4044: {
                            if po != 1 as ::core::ffi::c_int
                                && *(*vals.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    == *(*vals.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                && *(*vals.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    == *(*vals.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                && *(*vals.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                    == *(*vals.offset(j as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                && *(*vals.offset(i as isize))
                                    .offset(5 as ::core::ffi::c_int as isize)
                                    == *(*vals.offset(j as isize))
                                        .offset(5 as ::core::ffi::c_int as isize)
                                && *(*vals.offset(i as isize))
                                    .offset(6 as ::core::ffi::c_int as isize)
                                    == *(*vals.offset(j as isize))
                                        .offset(6 as ::core::ffi::c_int as isize)
                            {
                                'port_c_scope_4047: {
                                    po = 1 as ::core::ffi::c_int;
                                    k = j;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                if po == 0 as ::core::ffi::c_int {
                    'port_c_scope_4009: {
                        *flag.offset(i as isize) = knum;
                        knum += 1;
                    }
                } else {
                    'port_c_scope_4010: {
                        *flag.offset(i as isize) = *flag.offset(k as isize);
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3542: {
        i = 0 as ::core::ffi::c_int;
        while i < knum {
            'port_c_scope_3968: {
                'port_c_scope_3969: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 11 as ::core::ffi::c_int {
                        'port_c_scope_3973: {
                            *(*vals2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3543: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_3776: {
                j = *flag.offset(i as isize);
                *(*vals2.offset(j as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*vals.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*vals.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(3 as ::core::ffi::c_int as isize) =
                    *(*vals.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(5 as ::core::ffi::c_int as isize) =
                    *(*vals.offset(i as isize)).offset(5 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(6 as ::core::ffi::c_int as isize) =
                    *(*vals.offset(i as isize)).offset(6 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(7 as ::core::ffi::c_int as isize) +=
                    *(*vals.offset(i as isize)).offset(7 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(8 as ::core::ffi::c_int as isize) +=
                    *(*vals.offset(i as isize)).offset(8 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(9 as ::core::ffi::c_int as isize) +=
                    *(*vals.offset(i as isize)).offset(9 as ::core::ffi::c_int as isize);
                *(*vals2.offset(j as isize)).offset(10 as ::core::ffi::c_int as isize) +=
                    *(*vals.offset(i as isize)).offset(10 as ::core::ffi::c_int as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_3544: {
        i = 0 as ::core::ffi::c_int;
        while i < knum {
            'port_c_scope_3739: {
                *a.offset(i as isize) =
                    *(*vals2.offset(i as isize)).offset(7 as ::core::ffi::c_int as isize);
                *b.offset(i as isize) = i;
            }
            i += 1;
        }
    }
    qsort_double_int(knum as ::core::ffi::c_long, a, b);
    'port_c_scope_3546: {
        i = 0 as ::core::ffi::c_int;
        while i < knum {
            'port_c_scope_3641: {
                j = *b.offset(i as isize);
                printf(
                    b"%2d %10.5f %10.5f %10.5f   %2.0f %2.0f  %10.5f\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    j,
                    *(*vals2.offset(j as isize)).offset(1 as ::core::ffi::c_int as isize),
                    *(*vals2.offset(j as isize)).offset(2 as ::core::ffi::c_int as isize),
                    *(*vals2.offset(j as isize)).offset(3 as ::core::ffi::c_int as isize),
                    *(*vals2.offset(j as isize)).offset(5 as ::core::ffi::c_int as isize),
                    *(*vals2.offset(j as isize)).offset(6 as ::core::ffi::c_int as isize),
                    *(*vals2.offset(j as isize)).offset(7 as ::core::ffi::c_int as isize),
                );
            }
            i += 1;
        }
    }
    free(flag as *mut ::core::ffi::c_void);
    free(b as *mut ::core::ffi::c_void);
    'port_c_scope_3549: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_3604: {
                free(*vals.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(vals as *mut ::core::ffi::c_void);
    'port_c_scope_3551: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_3572: {
                free(*vals2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(vals2 as *mut ::core::ffi::c_void);
    free(a as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn qsort_double_int(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut AB: *mut dilists = ::core::ptr::null_mut::<dilists>();
    AB = malloc((::core::mem::size_of::<dilists>() as size_t).wrapping_mul(n as size_t))
        as *mut dilists;
    'port_c_scope_3394: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3469: {
                (*AB.offset(i as isize)).a = *a.offset(i as isize);
                (*AB.offset(i as isize)).b = *b.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dilists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3396: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3412: {
                *a.offset(i as isize) = (*AB.offset(i as isize)).a;
                *b.offset(i as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn dlists_cmp(
    mut x: *const dlists,
    mut y: *const dlists,
) -> ::core::ffi::c_int {
    return if (*x).a > (*y).a {
        -(1 as ::core::ffi::c_int)
    } else if (*y).a > (*x).a {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
