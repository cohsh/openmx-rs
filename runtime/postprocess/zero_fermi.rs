// Original source: source/zero_fermi.c.
// /******************************************************************
//
//   zero_fermi.c generates zero points and associated residues
//   of a continued fraction expansion terminated at M level
//   which is derived from a hypergeometric function.
//
//   This code is distributed under the constitution of GNU-GPL.
//
//   (C) Taisuke Ozaki (AIST-RICS)
//
//   The code and tables for the poles and residues can be downloadable
//   from http://staff.aist.go.jp/t-ozaki/
//
//   Log of zero_fermi.c:
//
//      26/Nov/2006  Released by T.Ozaki
//
//
//   **** HOW TO COMPILE *****
//
//   For example, if there is an ATLAS library, libatlas_p4.a,
//   in a directory, $ATLAS_LIB_DIR, then compile.
//
//   % gcc zero_fermi.c -lm -L$ATLAS_LIB_DIR -latlas_p4 -o zero_fermi
//
//   Binary files for ATLAS can be found in
//   http://www.theochem.ruhr-uni-bochum.de/~axel.kohlmeyer/cpmd-linux.html
//
//   **** USAGE ****
//
//   % ./zero_fermi 4
//
//   where '4' means the number of poles of the continued fraction of
//   the Fermi-Dirac function on the upper half complex plane.
//
//   **** OUTPUT ****
//
//    [ozaki@vtpcc01 exp]$ ./zero_fermi 4
//
//               pole                  residue
//
//     1  3.14159265364309e+00  -1.00000000028333e+00
//     2  9.42675965413364e+00  -1.00295747791527e+00
//     3  1.66063154702243e+01  -1.56204667295638e+00
//     4  4.63195086818196e+01  -1.44349958488449e+01
//
//   The 1st column: serial number
//   The 2nd column: the imaginary part of pole,
//                   note that the real is zero.
//   The 3rd column: residue
//
// ******************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn dsygv_(
        itype: *mut ::core::ffi::c_long,
        jobz: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        lda: *mut ::core::ffi::c_long,
        b: *mut ::core::ffi::c_double,
        ldb: *mut ::core::ffi::c_long,
        zp: *mut ::core::ffi::c_double,
        work: *mut ::core::ffi::c_double,
        lwork: *mut ::core::ffi::c_long,
        info: *mut ::core::ffi::c_long,
    ) -> ::core::ffi::c_int;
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
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut zp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Rp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    if argc != 2 as ::core::ffi::c_int {
        'port_c_scope_4237: {
            printf(
                b"\ncould not find the number of zeros\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    N = atof(*argv.offset(1 as ::core::ffi::c_int as isize)) as ::core::ffi::c_int;
    M = 2 as ::core::ffi::c_int * N;
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3457: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_4172: {
                let fresh0 = &raw mut *A.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3459: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_4124: {
                let fresh1 = &raw mut *B.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    zp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Rp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_3462: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_4040: {
                'port_c_scope_4041: {
                    j = 0 as ::core::ffi::c_int;
                    while j < M + 2 as ::core::ffi::c_int {
                        'port_c_scope_4045: {
                            *(*A.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*B.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3463: {
        i = 1 as ::core::ffi::c_int;
        while i <= M {
            'port_c_scope_4009: {
                *(*B.offset(i as isize)).offset(i as isize) =
                    2.0f64 * i as ::core::ffi::c_double - 1.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_3464: {
        i = 1 as ::core::ffi::c_int;
        while i <= M - 1 as ::core::ffi::c_int {
            'port_c_scope_3964: {
                *(*A.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize) = -0.5f64;
                *(*A.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize) = -0.5f64;
            }
            i += 1;
        }
    }
    'port_c_scope_3465: {
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut jobz: ::core::ffi::c_char = 'V' as i32 as ::core::ffi::c_char;
        let mut uplo: ::core::ffi::c_char = 'U' as i32 as ::core::ffi::c_char;
        static mut itype: ::core::ffi::c_long = 1 as ::core::ffi::c_long;
        static mut n: ::core::ffi::c_long = 0;
        static mut lda: ::core::ffi::c_long = 0;
        static mut ldb: ::core::ffi::c_long = 0;
        static mut lwork: ::core::ffi::c_long = 0;
        static mut info: ::core::ffi::c_long = 0;
        let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut b: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        n = M as ::core::ffi::c_long;
        lda = M as ::core::ffi::c_long;
        ldb = M as ::core::ffi::c_long;
        lwork = (3 as ::core::ffi::c_int * M) as ::core::ffi::c_long;
        a = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(n as size_t)
                .wrapping_mul(n as size_t),
        ) as *mut ::core::ffi::c_double;
        b = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(n as size_t)
                .wrapping_mul(n as size_t),
        ) as *mut ::core::ffi::c_double;
        work = malloc(
            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                .wrapping_mul(3 as size_t)
                .wrapping_mul(n as size_t),
        ) as *mut ::core::ffi::c_double;
        'port_c_scope_3616: {
            i = 0 as ::core::ffi::c_int;
            while (i as ::core::ffi::c_long) < n {
                'port_c_scope_3811: {
                    'port_c_scope_3812: {
                        j = 0 as ::core::ffi::c_int;
                        while (j as ::core::ffi::c_long) < n {
                            'port_c_scope_3816: {
                                *a.offset(
                                    (j as ::core::ffi::c_long * n + i as ::core::ffi::c_long)
                                        as isize,
                                ) = *(*A.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
                                *b.offset(
                                    (j as ::core::ffi::c_long * n + i as ::core::ffi::c_long)
                                        as isize,
                                ) = *(*B.offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset((j + 1 as ::core::ffi::c_int) as isize);
                            }
                            j += 1;
                        }
                    }
                }
                i += 1;
            }
        }
        dsygv_(
            &raw mut itype,
            &raw mut jobz,
            &raw mut uplo,
            &raw mut n,
            a,
            &raw mut lda,
            b,
            &raw mut ldb,
            zp,
            work,
            &raw mut lwork,
            &raw mut info,
        );
        'port_c_scope_3618: {
            i = n as ::core::ffi::c_int;
            while i >= 1 as ::core::ffi::c_int {
                'port_c_scope_3742: {
                    *zp.offset(i as isize) = *zp.offset((i - 1 as ::core::ffi::c_int) as isize);
                }
                i -= 1;
            }
        }
        'port_c_scope_3619: {
            i = 1 as ::core::ffi::c_int;
            while i as ::core::ffi::c_long <= n {
                'port_c_scope_3714: {
                    *zp.offset(i as isize) = 1.0f64 / *zp.offset(i as isize);
                }
                i += 1;
            }
        }
        'port_c_scope_3620: {
            i = 0 as ::core::ffi::c_int;
            while (i as ::core::ffi::c_long) < n {
                'port_c_scope_3648: {
                    *Rp.offset((i + 1 as ::core::ffi::c_int) as isize) = -*a
                        .offset((i as ::core::ffi::c_long * n) as isize)
                        * *a.offset((i as ::core::ffi::c_long * n) as isize)
                        * *zp.offset((i + 1 as ::core::ffi::c_int) as isize)
                        * *zp.offset((i + 1 as ::core::ffi::c_int) as isize)
                        * 0.250f64;
                }
                i += 1;
            }
        }
        free(a as *mut ::core::ffi::c_void);
        free(b as *mut ::core::ffi::c_void);
        free(work as *mut ::core::ffi::c_void);
    }
    printf(
        b"\n              pole                  residue\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    'port_c_scope_3467: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_3563: {
                printf(
                    b"%5d  %18.14e  %18.14e\n\0" as *const u8 as *const ::core::ffi::c_char,
                    i,
                    -*zp.offset(i as isize),
                    *Rp.offset(i as isize),
                );
            }
            i += 1;
        }
    }
    'port_c_scope_3468: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_3537: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_3470: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_3502: {
                free(*B.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(B as *mut ::core::ffi::c_void);
    free(zp as *mut ::core::ffi::c_void);
    free(Rp as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
