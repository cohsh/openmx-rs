// Original source: source/Lapack_LU_inverse.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn zgetrf_(
        m: *mut ::core::ffi::c_int,
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
    fn zgetri_(
        n: *mut ::core::ffi::c_int,
        a: *mut dcomplex,
        lda: *mut ::core::ffi::c_int,
        ipvt: *mut ::core::ffi::c_int,
        work: *mut dcomplex,
        lwork: *mut ::core::ffi::c_int,
        info: *mut ::core::ffi::c_int,
    );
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
pub unsafe extern "C" fn Lapack_LU_Zinverse(
    mut n: ::core::ffi::c_int,
    mut A: *mut dcomplex,
) -> ::core::ffi::c_int {
    LU_Zinverse_Kino(n, A);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn LU_Zinverse_Kino(
    mut n: ::core::ffi::c_int,
    mut A: *mut dcomplex,
) -> ::core::ffi::c_int {
    static mut thisprogram: *mut ::core::ffi::c_char = b"Lapack_LU_inverse\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    let mut ipiv: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut work: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut lwork: ::core::ffi::c_int = 0;
    let mut info: ::core::ffi::c_int = 0;
    ipiv =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    zgetrf_(&raw mut n, &raw mut n, A, &raw mut n, ipiv, &raw mut info);
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_8679: {
            printf(
                b"zgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_8580: {
        lwork = 4 as ::core::ffi::c_int * n;
        work = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
            as *mut dcomplex;
    }
    zgetri_(
        &raw mut n,
        A,
        &raw mut n,
        ipiv,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_8525: {
            printf(
                b"zgetrf failed, info=%i, %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                info,
                thisprogram,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    free(work as *mut ::core::ffi::c_void);
    free(ipiv as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn LU_Zinverse_Ozaki(
    mut n: ::core::ffi::c_int,
    mut A: *mut dcomplex,
) -> ::core::ffi::c_int {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut vecsize: ::core::ffi::c_int = 0;
    static mut w: dcomplex = dcomplex { r: 0., i: 0. };
    static mut sum: dcomplex = dcomplex { r: 0., i: 0. };
    static mut x: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut y: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut ia: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut a: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut b: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    static mut da: *mut *mut dcomplex = ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    vecsize = n + 4 as ::core::ffi::c_int;
    x = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut dcomplex;
    y = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut dcomplex;
    ia = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_10218: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_11591: {
                let fresh0 = &raw mut *ia.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    a = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_10220: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_11552: {
                let fresh1 = &raw mut *a.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    b = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_10222: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_11513: {
                let fresh2 = &raw mut *b.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    da = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(vecsize as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_10224: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_11474: {
                let fresh3 = &raw mut *da.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(vecsize as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_10225: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_11399: {
                'port_c_scope_11400: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_11404: {
                            (*(*a.offset(i as isize)).offset(j as isize)).r =
                                (*A.offset((i * n + j) as isize)).r;
                            (*(*a.offset(i as isize)).offset(j as isize)).i =
                                (*A.offset((i * n + j) as isize)).i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if n == -(1 as ::core::ffi::c_int) {
        'port_c_scope_10426: {
            'port_c_scope_11340: {
                i = 0 as ::core::ffi::c_int;
                while i < vecsize {
                    'port_c_scope_11344: {
                        'port_c_scope_11345: {
                            j = 0 as ::core::ffi::c_int;
                            while j < vecsize {
                                'port_c_scope_11349: {
                                    (*(*a.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                                    (*(*a.offset(i as isize)).offset(j as isize)).i = 0.0f64;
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
        'port_c_scope_10427: {
            'port_c_scope_10428: {
                i = 0 as ::core::ffi::c_int;
                while i < n {
                    'port_c_scope_11297: {
                        'port_c_scope_11298: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_11302: {
                                    *(*da.offset(i as isize)).offset(j as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_10429: {
                k = 0 as ::core::ffi::c_int;
                while k < n - 1 as ::core::ffi::c_int {
                    'port_c_scope_11090: {
                        w = MyRCdiv(1.0f64, *(*a.offset(k as isize)).offset(k as isize));
                        'port_c_scope_11092: {
                            i = k + 1 as ::core::ffi::c_int;
                            while i < n {
                                'port_c_scope_11096: {
                                    *(*a.offset(i as isize)).offset(k as isize) =
                                        MyCmul(w, *(*a.offset(i as isize)).offset(k as isize));
                                    'port_c_scope_11098: {
                                        j = k + 1 as ::core::ffi::c_int;
                                        while j < n {
                                            'port_c_scope_11102: {
                                                *(*a.offset(i as isize)).offset(j as isize) =
                                                    MyCsub(
                                                        *(*a.offset(i as isize)).offset(j as isize),
                                                        MyCmul(
                                                            *(*a.offset(i as isize))
                                                                .offset(k as isize),
                                                            *(*a.offset(k as isize))
                                                                .offset(j as isize),
                                                        ),
                                                    );
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_10430: {
                k = 0 as ::core::ffi::c_int;
                while k < n {
                    'port_c_scope_10679: {
                        'port_c_scope_10680: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n {
                                'port_c_scope_10989: {
                                    if i == k {
                                        *y.offset(i as isize) = MyComplex(1.0f64, 0.0f64);
                                    } else {
                                        *y.offset(i as isize) = MyComplex(0.0f64, 0.0f64);
                                    }
                                    'port_c_scope_10991: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= i - 1 as ::core::ffi::c_int {
                                            'port_c_scope_10995: {
                                                *y.offset(i as isize) = MyCsub(
                                                    *y.offset(i as isize),
                                                    MyCmul(
                                                        *(*a.offset(i as isize)).offset(j as isize),
                                                        *y.offset(j as isize),
                                                    ),
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_10681: {
                            i = n - 1 as ::core::ffi::c_int;
                            while 0 as ::core::ffi::c_int <= i {
                                'port_c_scope_10685: {
                                    *x.offset(i as isize) = *y.offset(i as isize);
                                    'port_c_scope_10687: {
                                        j = n - 1 as ::core::ffi::c_int;
                                        while i + 1 as ::core::ffi::c_int <= j {
                                            'port_c_scope_10881: {
                                                *x.offset(i as isize) = MyCsub(
                                                    *x.offset(i as isize),
                                                    MyCmul(
                                                        *(*a.offset(i as isize)).offset(j as isize),
                                                        *x.offset(j as isize),
                                                    ),
                                                );
                                            }
                                            j -= 1;
                                        }
                                    }
                                    *x.offset(i as isize) = MyCdiv(
                                        *x.offset(i as isize),
                                        *(*a.offset(i as isize)).offset(i as isize),
                                    );
                                    *(*ia.offset(i as isize)).offset(k as isize) =
                                        *x.offset(i as isize);
                                }
                                i -= 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_10431: {
                i = 0 as ::core::ffi::c_int;
                while i < n {
                    'port_c_scope_10482: {
                        'port_c_scope_10483: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_10487: {
                                    sum = MyComplex(0.0f64, 0.0f64);
                                    'port_c_scope_10489: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < n {
                                            'port_c_scope_10507: {
                                                sum = MyCadd(
                                                    sum,
                                                    MyCmul(
                                                        *(*da.offset(i as isize))
                                                            .offset(k as isize),
                                                        *(*ia.offset(k as isize))
                                                            .offset(j as isize),
                                                    ),
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    *(*b.offset(i as isize)).offset(j as isize) = sum;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_10432: {
                i = 0 as ::core::ffi::c_int;
                while i < n {
                    'port_c_scope_10436: {
                        'port_c_scope_10437: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n {
                                'port_c_scope_10441: {
                                    *(*a.offset(i as isize)).offset(j as isize) =
                                        *(*ia.offset(i as isize)).offset(j as isize);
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
    'port_c_scope_10227: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_10379: {
                'port_c_scope_10380: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_10384: {
                            *A.offset((i * n + j) as isize) =
                                *(*a.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(x as *mut ::core::ffi::c_void);
    free(y as *mut ::core::ffi::c_void);
    'port_c_scope_10230: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_10342: {
                free(*ia.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ia as *mut ::core::ffi::c_void);
    'port_c_scope_10232: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_10312: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    'port_c_scope_10234: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_10282: {
                free(*b.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(b as *mut ::core::ffi::c_void);
    'port_c_scope_10236: {
        i = 0 as ::core::ffi::c_int;
        while i < vecsize {
            'port_c_scope_10250: {
                free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(da as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn MyComplex(
    mut re: ::core::ffi::c_double,
    mut im: ::core::ffi::c_double,
) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = re;
    c.i = im;
    return c;
}
unsafe extern "C" fn MyCadd(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r + b.r;
    c.i = a.i + b.i;
    return c;
}
unsafe extern "C" fn MyCmul(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r * b.r - a.i * b.i;
    c.i = a.i * b.r + a.r * b.i;
    return c;
}
unsafe extern "C" fn MyCdiv(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    let mut r: ::core::ffi::c_double = 0.;
    let mut den: ::core::ffi::c_double = 0.;
    if fabs(b.r) >= fabs(b.i) {
        'port_c_scope_10739: {
            r = b.i / b.r;
            den = b.r + r * b.i;
            c.r = (a.r + r * a.i) / den;
            c.i = (a.i - r * a.r) / den;
        }
    } else {
        'port_c_scope_10740: {
            r = b.r / b.i;
            den = b.i + r * b.r;
            c.r = (a.r * r + a.i) / den;
            c.i = (a.i * r - a.r) / den;
        }
    }
    return c;
}
unsafe extern "C" fn MyCsub(mut a: dcomplex, mut b: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    c.r = a.r - b.r;
    c.i = a.i - b.i;
    return c;
}
unsafe extern "C" fn MyRCdiv(mut x: ::core::ffi::c_double, mut a: dcomplex) -> dcomplex {
    let mut c: dcomplex = dcomplex { r: 0., i: 0. };
    let mut xx: ::core::ffi::c_double = 0.;
    let mut yy: ::core::ffi::c_double = 0.;
    let mut w: ::core::ffi::c_double = 0.;
    xx = a.r;
    yy = a.i;
    w = xx * xx + yy * yy;
    c.r = x * a.r / w;
    c.i = -x * a.i / w;
    return c;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
