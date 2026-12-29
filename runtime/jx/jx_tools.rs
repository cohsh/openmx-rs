// Original source: source/jx_tools.c.
// /*
// Useful functions and subroutines optimized for jx.
// */
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn zhegv_(
        itype: *mut INTEGER,
        jobz: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut dcomplex,
        lda: *mut INTEGER,
        b: *mut dcomplex,
        ldb: *mut INTEGER,
        w: *mut ::core::ffi::c_double,
        work: *mut dcomplex,
        lwork: *mut INTEGER,
        rwork: *mut ::core::ffi::c_double,
        info: *mut INTEGER,
    );
    fn dsygv_(
        itype: *mut INTEGER,
        jobz: *mut ::core::ffi::c_char,
        uplo: *mut ::core::ffi::c_char,
        n: *mut INTEGER,
        a: *mut ::core::ffi::c_double,
        lda: *mut INTEGER,
        b: *mut ::core::ffi::c_double,
        ldb: *mut INTEGER,
        w: *mut ::core::ffi::c_double,
        work: *mut ::core::ffi::c_double,
        lwork: *mut INTEGER,
        info: *mut INTEGER,
    );
    fn dsyevx_(
        JOBZ: *mut ::core::ffi::c_char,
        RANGE: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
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
        LWORK: *mut INTEGER,
        IWORK: *mut INTEGER,
        IFAIL: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgetrf_(
        M: *mut INTEGER,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgetri_(
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn zheev_(
        JOBZ: *mut ::core::ffi::c_char,
        UPLO: *mut ::core::ffi::c_char,
        N: *mut INTEGER,
        A: *mut dcomplex,
        LDA: *mut INTEGER,
        W: *mut ::core::ffi::c_double,
        WORK: *mut dcomplex,
        LWORK: *mut INTEGER,
        RWORK: *mut ::core::ffi::c_double,
        INFO: *mut INTEGER,
    );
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
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    );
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
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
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

#[no_mangle]
pub unsafe extern "C" fn matmul_dcomplex_lapack(
    mut typeA: *mut ::core::ffi::c_char,
    mut typeB: *mut ::core::ffi::c_char,
    mut m: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut A_2d: *mut *mut dcomplex,
    mut B_2d: *mut *mut dcomplex,
    mut C_2d: *mut *mut dcomplex,
) {
    static mut A_1d: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut B_1d: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut C_1d: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    static mut dcplx1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut dcplx0: dcomplex = dcomplex { r: 0., i: 0. };
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut nrow_A: ::core::ffi::c_int = 0;
    static mut nrow_B: ::core::ffi::c_int = 0;
    static mut ncol_A: ::core::ffi::c_int = 0;
    static mut ncol_B: ::core::ffi::c_int = 0;
    dcplx1.r = 1.0f64;
    dcplx1.i = 0.0f64;
    dcplx0.r = 0.0f64;
    dcplx0.i = 0.0f64;
    A_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(m as size_t)
            .wrapping_mul(k as size_t),
    ) as *mut dcomplex;
    B_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(k as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    C_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(m as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut dcomplex;
    if strcmp(typeA, b"N\0" as *const u8 as *const ::core::ffi::c_char) == 0 as ::core::ffi::c_int {
        'port_c_scope_10471: {
            nrow_A = m;
            ncol_A = k;
        }
    } else {
        'port_c_scope_10472: {
            nrow_A = k;
            ncol_A = m;
        }
    }
    'port_c_scope_10212: {
        i = 0 as ::core::ffi::c_int;
        while i < nrow_A {
            'port_c_scope_10420: {
                'port_c_scope_10421: {
                    j = 0 as ::core::ffi::c_int;
                    while j < ncol_A {
                        'port_c_scope_10425: {
                            *A_1d.offset((i + nrow_A * j) as isize) = *(*A_2d
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if strcmp(typeB, b"N\0" as *const u8 as *const ::core::ffi::c_char) == 0 as ::core::ffi::c_int {
        'port_c_scope_10384: {
            nrow_B = k;
            ncol_B = n;
        }
    } else {
        'port_c_scope_10385: {
            nrow_B = n;
            ncol_B = k;
        }
    }
    'port_c_scope_10214: {
        i = 0 as ::core::ffi::c_int;
        while i < nrow_B {
            'port_c_scope_10333: {
                'port_c_scope_10334: {
                    j = 0 as ::core::ffi::c_int;
                    while j < ncol_B {
                        'port_c_scope_10338: {
                            *B_1d.offset((i + nrow_B * j) as isize) = *(*B_2d
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    zgemm_(
        typeA,
        typeB,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut dcplx1,
        A_1d,
        &raw mut nrow_A,
        B_1d,
        &raw mut nrow_B,
        &raw mut dcplx0,
        C_1d,
        &raw mut m,
    );
    'port_c_scope_10216: {
        i = 0 as ::core::ffi::c_int;
        while i < m {
            'port_c_scope_10245: {
                'port_c_scope_10246: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_10250: {
                            *(*C_2d.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                *C_1d.offset((i + m * j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A_1d as *mut ::core::ffi::c_void);
    free(B_1d as *mut ::core::ffi::c_void);
    free(C_1d as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn matmul_double_lapack(
    mut typeA: *mut ::core::ffi::c_char,
    mut typeB: *mut ::core::ffi::c_char,
    mut m: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut A_2d: *mut *mut ::core::ffi::c_double,
    mut B_2d: *mut *mut ::core::ffi::c_double,
    mut C_2d: *mut *mut ::core::ffi::c_double,
) {
    static mut A_1d: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut B_1d: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut C_1d: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut dble1: ::core::ffi::c_double = 0.;
    static mut dble0: ::core::ffi::c_double = 0.;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut nrow_A: ::core::ffi::c_int = 0;
    static mut nrow_B: ::core::ffi::c_int = 0;
    static mut ncol_A: ::core::ffi::c_int = 0;
    static mut ncol_B: ::core::ffi::c_int = 0;
    dble1 = 1.0f64;
    dble0 = 0.0f64;
    A_1d = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(m as size_t)
            .wrapping_mul(k as size_t),
    ) as *mut ::core::ffi::c_double;
    B_1d = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(k as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    C_1d = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(m as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    if strcmp(typeA, b"N\0" as *const u8 as *const ::core::ffi::c_char) == 0 as ::core::ffi::c_int {
        'port_c_scope_10843: {
            nrow_A = m;
            ncol_A = k;
        }
    } else {
        'port_c_scope_10844: {
            nrow_A = k;
            ncol_A = m;
        }
    }
    'port_c_scope_10587: {
        i = 0 as ::core::ffi::c_int;
        while i < nrow_A {
            'port_c_scope_10792: {
                'port_c_scope_10793: {
                    j = 0 as ::core::ffi::c_int;
                    while j < ncol_A {
                        'port_c_scope_10797: {
                            *A_1d.offset((i + nrow_A * j) as isize) = *(*A_2d
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if strcmp(typeB, b"N\0" as *const u8 as *const ::core::ffi::c_char) == 0 as ::core::ffi::c_int {
        'port_c_scope_10758: {
            nrow_B = k;
            ncol_B = n;
        }
    } else {
        'port_c_scope_10759: {
            nrow_B = n;
            ncol_B = k;
        }
    }
    'port_c_scope_10589: {
        i = 0 as ::core::ffi::c_int;
        while i < nrow_B {
            'port_c_scope_10707: {
                'port_c_scope_10708: {
                    j = 0 as ::core::ffi::c_int;
                    while j < ncol_B {
                        'port_c_scope_10712: {
                            *B_1d.offset((i + nrow_B * j) as isize) = *(*B_2d
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dgemm_(
        typeA,
        typeB,
        &raw mut m,
        &raw mut n,
        &raw mut k,
        &raw mut dble1,
        A_1d,
        &raw mut nrow_A,
        B_1d,
        &raw mut nrow_B,
        &raw mut dble0,
        C_1d,
        &raw mut m,
    );
    'port_c_scope_10591: {
        i = 0 as ::core::ffi::c_int;
        while i < m {
            'port_c_scope_10619: {
                'port_c_scope_10620: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_10624: {
                            *(*C_2d.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                *C_1d.offset((i + m * j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A_1d as *mut ::core::ffi::c_void);
    free(B_1d as *mut ::core::ffi::c_void);
    free(C_1d as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn k_inversion(
    mut i: ::core::ffi::c_int,
    mut j: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut mi: ::core::ffi::c_int,
    mut mj: ::core::ffi::c_int,
    mut mk: ::core::ffi::c_int,
    mut ii: *mut ::core::ffi::c_int,
    mut ij: *mut ::core::ffi::c_int,
    mut ik: *mut ::core::ffi::c_int,
) {
    *ii = mi - i - 1 as ::core::ffi::c_int;
    *ij = mj - j - 1 as ::core::ffi::c_int;
    *ik = mk - k - 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Overlap_Band(
    mut OLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut S: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut wanA: ::core::ffi::c_int = 0;
    static mut wanB: ::core::ffi::c_int = 0;
    static mut tnoA: ::core::ffi::c_int = 0;
    static mut tnoB: ::core::ffi::c_int = 0;
    static mut Anum: ::core::ffi::c_int = 0;
    static mut Bnum: ::core::ffi::c_int = 0;
    static mut NUM: ::core::ffi::c_int = 0;
    static mut GA_AN: ::core::ffi::c_int = 0;
    static mut LB_AN: ::core::ffi::c_int = 0;
    static mut GB_AN: ::core::ffi::c_int = 0;
    static mut l1: ::core::ffi::c_int = 0;
    static mut l2: ::core::ffi::c_int = 0;
    static mut l3: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut S1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut S2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kRn: ::core::ffi::c_double = 0.;
    static mut si: ::core::ffi::c_double = 0.;
    static mut co: ::core::ffi::c_double = 0.;
    static mut s: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_11711: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_12316: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    S1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11715: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12265: {
                let fresh0 = &raw mut *S1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    S2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11717: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12226: {
                let fresh1 = &raw mut *S2.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*S.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        NUM as ::core::ffi::c_double;
    'port_c_scope_11719: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_12165: {
                'port_c_scope_12166: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_12170: {
                            *(*S1.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*S2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11720: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_11849: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_11852: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_11856: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_11867: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_11871: {
                                        'port_c_scope_11872: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_11876: {
                                                    s = *(*(*(*OLP.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    *(*S1.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) = *(*S1
                                                        .offset((Anum + i) as isize))
                                                    .offset((Bnum + j) as isize)
                                                        + s * co;
                                                    *(*S2.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) = *(*S2
                                                        .offset((Anum + i) as isize))
                                                    .offset((Bnum + j) as isize)
                                                        + s * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_11721: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_11778: {
                'port_c_scope_11779: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_11783: {
                            (*(*S.offset(i as isize)).offset(j as isize)).r =
                                *(*S1.offset(i as isize)).offset(j as isize);
                            (*(*S.offset(i as isize)).offset(j as isize)).i =
                                *(*S2.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11722: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_11742: {
                free(*S1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*S2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S1 as *mut ::core::ffi::c_void);
    free(S2 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Hamiltonian_Band(
    mut RH: *mut *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut *mut dcomplex,
    mut MP: *mut ::core::ffi::c_int,
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut wanA: ::core::ffi::c_int = 0;
    static mut wanB: ::core::ffi::c_int = 0;
    static mut tnoA: ::core::ffi::c_int = 0;
    static mut tnoB: ::core::ffi::c_int = 0;
    static mut Anum: ::core::ffi::c_int = 0;
    static mut Bnum: ::core::ffi::c_int = 0;
    static mut NUM: ::core::ffi::c_int = 0;
    static mut GA_AN: ::core::ffi::c_int = 0;
    static mut LB_AN: ::core::ffi::c_int = 0;
    static mut GB_AN: ::core::ffi::c_int = 0;
    static mut l1: ::core::ffi::c_int = 0;
    static mut l2: ::core::ffi::c_int = 0;
    static mut l3: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut H2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut kRn: ::core::ffi::c_double = 0.;
    static mut si: ::core::ffi::c_double = 0.;
    static mut co: ::core::ffi::c_double = 0.;
    static mut h: ::core::ffi::c_double = 0.;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_12362: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_12967: {
                *MP.offset(i as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    NUM = Anum - 1 as ::core::ffi::c_int;
    n2 = NUM + 2 as ::core::ffi::c_int;
    H1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12366: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12916: {
                let fresh2 = &raw mut *H1.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12368: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12877: {
                let fresh3 = &raw mut *H2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    (*(*H.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize)).r =
        2.0f64 * NUM as ::core::ffi::c_double;
    'port_c_scope_12370: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_12814: {
                'port_c_scope_12815: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_12819: {
                            *(*H1.offset(i as isize)).offset(j as isize) = 0.0f64;
                            *(*H2.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_12371: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_12500: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_12503: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_12507: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn = k1 * l1 as ::core::ffi::c_double
                                + k2 * l2 as ::core::ffi::c_double
                                + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            Bnum = *MP.offset(GB_AN as isize);
                            'port_c_scope_12518: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_12522: {
                                        'port_c_scope_12523: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_12527: {
                                                    h = *(*(*(*RH.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    *(*H1.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) = *(*H1
                                                        .offset((Anum + i) as isize))
                                                    .offset((Bnum + j) as isize)
                                                        + h * co;
                                                    *(*H2.offset((Anum + i) as isize))
                                                        .offset((Bnum + j) as isize) = *(*H2
                                                        .offset((Anum + i) as isize))
                                                    .offset((Bnum + j) as isize)
                                                        + h * si;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_12372: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM {
            'port_c_scope_12429: {
                'port_c_scope_12430: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM {
                        'port_c_scope_12434: {
                            (*(*H.offset(i as isize)).offset(j as isize)).r =
                                *(*H1.offset(i as isize)).offset(j as isize);
                            (*(*H.offset(i as isize)).offset(j as isize)).i =
                                *(*H2.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_12373: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12393: {
                free(*H1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*H2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    free(H2 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Eigen_lapack(
    mut a: *mut *mut ::core::ffi::c_double,
    mut ko: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
) {
    static mut name: *mut ::core::ffi::c_char =
        b"Eigen_lapack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut RANGE: *mut ::core::ffi::c_char =
        b"A\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut LDA: ::core::ffi::c_int = n;
    let mut VL: ::core::ffi::c_double = 0.;
    let mut VU: ::core::ffi::c_double = 0.;
    let mut IL: ::core::ffi::c_int = 0;
    let mut IU: ::core::ffi::c_int = 0;
    let mut ABSTOL: ::core::ffi::c_double = 1.0e-10f64;
    let mut M: ::core::ffi::c_int = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Z: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LDZ: ::core::ffi::c_int = n;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IWORK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut IFAIL: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    Z = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(n as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = n * 8 as ::core::ffi::c_int;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    IWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(n as size_t)
            .wrapping_mul(5 as size_t),
    ) as *mut ::core::ffi::c_int;
    IFAIL =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(n as size_t))
            as *mut ::core::ffi::c_int;
    'port_c_scope_10954: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_11198: {
                'port_c_scope_11199: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_11203: {
                            *A.offset((i * n + j) as isize) = *(*a
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset((j + 1 as ::core::ffi::c_int) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dsyevx_(
        JOBZ,
        RANGE,
        UPLO,
        &raw mut n,
        A,
        &raw mut LDA,
        &raw mut VL,
        &raw mut VU,
        &raw mut IL,
        &raw mut IU,
        &raw mut ABSTOL,
        &raw mut M,
        ko,
        Z,
        &raw mut LDZ,
        WORK,
        &raw mut LWORK,
        IWORK as *mut INTEGER,
        IFAIL as *mut INTEGER,
        &raw mut INFO,
    );
    'port_c_scope_10956: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_11075: {
                'port_c_scope_11076: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_11080: {
                            *(*a.offset((j + 1 as ::core::ffi::c_int) as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                *Z.offset((i * n + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10957: {
        i = n;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_11047: {
                *ko.offset(i as isize) = *ko.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    if INFO > 0 as ::core::ffi::c_int {
        'port_c_scope_11029: {
            printf(
                b"\n%s: error in dsyevx_, info=%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
        }
    }
    if INFO < 0 as ::core::ffi::c_int {
        'port_c_scope_11001: {
            printf(
                b"%s: info=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
                INFO,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    free(IFAIL as *mut ::core::ffi::c_void);
    free(IWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    free(Z as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn EigenBand_lapack(
    mut A: *mut *mut dcomplex,
    mut W: *mut ::core::ffi::c_double,
    mut N: ::core::ffi::c_int,
) {
    static mut JOBZ: *mut ::core::ffi::c_char =
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    static mut UPLO: *mut ::core::ffi::c_char =
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut A0: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A0 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    'port_c_scope_11335: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_11582: {
                'port_c_scope_11583: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_11587: {
                            *A0.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*A.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * N - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        JOBZ,
        UPLO,
        &raw mut N,
        A0,
        &raw mut N,
        W,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    if INFO != 0 as ::core::ffi::c_int {
        'port_c_scope_11482: {
            printf(
                b"************************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"  EigenBand_lapack: cheev_()=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                INFO,
            );
            printf(
                b"************************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_11341: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_11398: {
                'port_c_scope_11399: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_11403: {
                            (*(*A.offset(i as isize)).offset(j as isize)).r = (*A0.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*A.offset(i as isize)).offset(j as isize)).i = (*A0.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11342: {
        i = N;
        while i >= 1 as ::core::ffi::c_int {
            'port_c_scope_11370: {
                *W.offset(i as isize) = *W.offset((i - 1 as ::core::ffi::c_int) as isize);
            }
            i -= 1;
        }
    }
    free(A0 as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn matinv_double_lapack(
    mut A: *mut *mut ::core::ffi::c_double,
    mut N: ::core::ffi::c_int,
) {
    let mut A_1d: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut WORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IPIV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A_1d = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_13045: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_13198: {
                'port_c_scope_13199: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_13203: {
                            *A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*A.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(LWORK as size_t),
    ) as *mut ::core::ffi::c_double;
    IPIV =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(N as size_t))
            as *mut ::core::ffi::c_int;
    dgetrf_(
        &raw mut N,
        &raw mut N,
        A_1d,
        &raw mut N,
        IPIV as *mut INTEGER,
        &raw mut INFO,
    );
    dgetri_(
        &raw mut N,
        A_1d,
        &raw mut N,
        IPIV as *mut INTEGER,
        WORK,
        &raw mut LWORK,
        &raw mut INFO,
    );
    free(IPIV as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    'port_c_scope_13053: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_13065: {
                'port_c_scope_13066: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_13070: {
                            *(*A.offset(i as isize)).offset(j as isize) = *A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            );
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A_1d as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn matinv_dcplx_lapack(mut A: *mut *mut dcomplex, mut N: ::core::ffi::c_int) {
    let mut A_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut IPIV: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    A_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    'port_c_scope_13276: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_13461: {
                'port_c_scope_13462: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_13466: {
                            *A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*A.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    IPIV =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(N as size_t))
            as *mut ::core::ffi::c_int;
    zgetrf_(
        &raw mut N,
        &raw mut N,
        A_1d,
        &raw mut N,
        IPIV,
        &raw mut INFO,
    );
    zgetri_(
        &raw mut N,
        A_1d,
        &raw mut N,
        IPIV,
        WORK,
        &raw mut LWORK,
        &raw mut INFO,
    );
    free(IPIV as *mut ::core::ffi::c_void);
    free(WORK as *mut ::core::ffi::c_void);
    'port_c_scope_13284: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_13296: {
                'port_c_scope_13297: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_13301: {
                            (*(*A.offset(i as isize)).offset(j as isize)).r = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*A.offset(i as isize)).offset(j as isize)).i = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A_1d as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}
#[no_mangle]
pub unsafe extern "C" fn zero_cfrac(
    mut N: ::core::ffi::c_int,
    mut zp: *mut dcomplex,
    mut Rp: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut zp0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Rp0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    M = 2 as ::core::ffi::c_int * N;
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_13537: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_14255: {
                let fresh4 = &raw mut *A.offset(i as isize);
                *fresh4 = malloc(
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
    'port_c_scope_13539: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_14207: {
                let fresh5 = &raw mut *B.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    zp0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    Rp0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((M + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_13542: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_14123: {
                'port_c_scope_14124: {
                    j = 0 as ::core::ffi::c_int;
                    while j < M + 2 as ::core::ffi::c_int {
                        'port_c_scope_14128: {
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
    'port_c_scope_13543: {
        i = 1 as ::core::ffi::c_int;
        while i <= M {
            'port_c_scope_14092: {
                *(*B.offset(i as isize)).offset(i as isize) =
                    2.0f64 * i as ::core::ffi::c_double - 1.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_13544: {
        i = 1 as ::core::ffi::c_int;
        while i <= M - 1 as ::core::ffi::c_int {
            'port_c_scope_14047: {
                *(*A.offset(i as isize)).offset((i + 1 as ::core::ffi::c_int) as isize) = -0.5f64;
                *(*A.offset((i + 1 as ::core::ffi::c_int) as isize)).offset(i as isize) = -0.5f64;
            }
            i += 1;
        }
    }
    'port_c_scope_13545: {
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut jobz: ::core::ffi::c_char = 'V' as i32 as ::core::ffi::c_char;
        let mut uplo: ::core::ffi::c_char = 'U' as i32 as ::core::ffi::c_char;
        static mut itype: INTEGER = 1 as INTEGER;
        static mut n: INTEGER = 0;
        static mut lda: INTEGER = 0;
        static mut ldb: INTEGER = 0;
        static mut lwork: INTEGER = 0;
        static mut info: INTEGER = 0;
        let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut b: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        n = M as INTEGER;
        lda = M as INTEGER;
        ldb = M as INTEGER;
        lwork = (3 as ::core::ffi::c_int * M) as INTEGER;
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
        'port_c_scope_13715: {
            i = 0 as ::core::ffi::c_int;
            while i < n {
                'port_c_scope_13905: {
                    'port_c_scope_13906: {
                        j = 0 as ::core::ffi::c_int;
                        while j < n {
                            'port_c_scope_13910: {
                                *a.offset((j * n as ::core::ffi::c_int + i) as isize) = *(*A
                                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset((j + 1 as ::core::ffi::c_int) as isize);
                                *b.offset((j * n as ::core::ffi::c_int + i) as isize) = *(*B
                                    .offset((i + 1 as ::core::ffi::c_int) as isize))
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
            zp0,
            work,
            &raw mut lwork,
            &raw mut info,
        );
        'port_c_scope_13717: {
            i = n as ::core::ffi::c_int;
            while i >= 1 as ::core::ffi::c_int {
                'port_c_scope_13838: {
                    *zp0.offset(i as isize) = *zp0.offset((i - 1 as ::core::ffi::c_int) as isize);
                }
                i -= 1;
            }
        }
        'port_c_scope_13718: {
            i = 1 as ::core::ffi::c_int;
            while i <= n {
                'port_c_scope_13810: {
                    *zp0.offset(i as isize) = -1.0f64 / *zp0.offset(i as isize);
                }
                i += 1;
            }
        }
        'port_c_scope_13719: {
            i = 0 as ::core::ffi::c_int;
            while i < n {
                'port_c_scope_13747: {
                    *Rp0.offset((i + 1 as ::core::ffi::c_int) as isize) = -*a
                        .offset((i as INTEGER * n) as isize)
                        * *a.offset((i as INTEGER * n) as isize)
                        * *zp0.offset((i + 1 as ::core::ffi::c_int) as isize)
                        * *zp0.offset((i + 1 as ::core::ffi::c_int) as isize)
                        * 0.250f64;
                }
                i += 1;
            }
        }
        free(a as *mut ::core::ffi::c_void);
        free(b as *mut ::core::ffi::c_void);
        free(work as *mut ::core::ffi::c_void);
    }
    'port_c_scope_13546: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_13638: {
                (*zp.offset((i - 1 as ::core::ffi::c_int) as isize)).r = 0.0f64;
                (*zp.offset((i - 1 as ::core::ffi::c_int) as isize)).i = *zp0.offset(i as isize);
                (*Rp.offset((i - 1 as ::core::ffi::c_int) as isize)).r = *Rp0.offset(i as isize);
                (*Rp.offset((i - 1 as ::core::ffi::c_int) as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_13547: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_13612: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_13549: {
        i = 0 as ::core::ffi::c_int;
        while i < M + 2 as ::core::ffi::c_int {
            'port_c_scope_13577: {
                free(*B.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(B as *mut ::core::ffi::c_void);
    free(zp0 as *mut ::core::ffi::c_void);
    free(Rp0 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn gen_eigval_herm(
    mut A: *mut *mut dcomplex,
    mut B: *mut *mut dcomplex,
    mut V: *mut ::core::ffi::c_double,
    mut N: ::core::ffi::c_int,
) {
    let mut A_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut C_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut D_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A_eig: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut B_eig: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    static mut dcplx1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut dcplx0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut temp: ::core::ffi::c_double = 0.;
    dcplx1.r = 1.0f64;
    dcplx1.i = 0.0f64;
    dcplx0.r = 0.0f64;
    dcplx0.i = 0.0f64;
    A_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    B_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    C_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    D_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    'port_c_scope_14332: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_15034: {
                'port_c_scope_15035: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_15039: {
                            *A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*A.offset(i as isize)).offset(j as isize);
                            *B_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*B.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    A_eig = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    B_eig = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * N - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        B_1d,
        &raw mut N,
        B_eig,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    zgemm_(
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        &raw mut N,
        &raw mut N,
        &raw mut dcplx1,
        B_1d,
        &raw mut N,
        A_1d,
        &raw mut N,
        &raw mut dcplx0,
        C_1d,
        &raw mut N,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        &raw mut N,
        &raw mut N,
        &raw mut dcplx1,
        C_1d,
        &raw mut N,
        B_1d,
        &raw mut N,
        &raw mut dcplx0,
        D_1d,
        &raw mut N,
    );
    'port_c_scope_14341: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_14743: {
                'port_c_scope_14744: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_14748: {
                            (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*D_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r / (sqrt(*B_eig.offset((i - 1 as ::core::ffi::c_int) as isize))
                                * sqrt(*B_eig.offset((j - 1 as ::core::ffi::c_int) as isize)));
                            (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*D_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i / (sqrt(*B_eig.offset((i - 1 as ::core::ffi::c_int) as isize))
                                * sqrt(*B_eig.offset((j - 1 as ::core::ffi::c_int) as isize)));
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * N - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zheev_(
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        A_1d,
        &raw mut N,
        A_eig,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    'port_c_scope_14349: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_14538: {
                'port_c_scope_14539: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_14543: {
                            (*C_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r / sqrt(*B_eig.offset((i - 1 as ::core::ffi::c_int) as isize));
                            (*C_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i / sqrt(*B_eig.offset((i - 1 as ::core::ffi::c_int) as isize));
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        &raw mut N,
        &raw mut N,
        &raw mut dcplx1,
        B_1d,
        &raw mut N,
        C_1d,
        &raw mut N,
        &raw mut dcplx0,
        A_1d,
        &raw mut N,
    );
    'port_c_scope_14351: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_14403: {
                *V.offset(i as isize) = *A_eig.offset((i - 1 as ::core::ffi::c_int) as isize);
                'port_c_scope_14405: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_14409: {
                            (*(*A.offset(i as isize)).offset(j as isize)).r = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*A.offset(i as isize)).offset(j as isize)).i = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(A_1d as *mut ::core::ffi::c_void);
    free(B_1d as *mut ::core::ffi::c_void);
    free(C_1d as *mut ::core::ffi::c_void);
    free(D_1d as *mut ::core::ffi::c_void);
    free(A_eig as *mut ::core::ffi::c_void);
    free(B_eig as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn gen_eigval_herm_lapack(
    mut A: *mut *mut dcomplex,
    mut B: *mut *mut dcomplex,
    mut V: *mut ::core::ffi::c_double,
    mut N: ::core::ffi::c_int,
) {
    let mut A_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B_1d: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut A_eig: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ITYPE: ::core::ffi::c_int = 0;
    let mut LWORK: ::core::ffi::c_int = 0;
    let mut WORK: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut RWORK: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    static mut dcplx1: dcomplex = dcomplex { r: 0., i: 0. };
    static mut dcplx0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut INFO: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    dcplx1.r = 1.0f64;
    dcplx1.i = 0.0f64;
    dcplx0.r = 0.0f64;
    dcplx0.i = 0.0f64;
    A_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    B_1d = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(N as size_t)
            .wrapping_mul(N as size_t),
    ) as *mut dcomplex;
    'port_c_scope_15214: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_15449: {
                'port_c_scope_15450: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_15454: {
                            *A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*A.offset(i as isize)).offset(j as isize);
                            *B_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ) = *(*B.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    A_eig = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    ITYPE = 1 as ::core::ffi::c_int;
    LWORK = 3 as ::core::ffi::c_int * N;
    WORK = malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(LWORK as size_t))
        as *mut dcomplex;
    RWORK = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * N - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    zhegv_(
        &raw mut ITYPE,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut N,
        A_1d,
        &raw mut N,
        B_1d,
        &raw mut N,
        A_eig,
        WORK,
        &raw mut LWORK,
        RWORK,
        &raw mut INFO,
    );
    'port_c_scope_15221: {
        i = 1 as ::core::ffi::c_int;
        while i <= N {
            'port_c_scope_15265: {
                *V.offset(i as isize) = *A_eig.offset((i - 1 as ::core::ffi::c_int) as isize);
                'port_c_scope_15267: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= N {
                        'port_c_scope_15271: {
                            (*(*A.offset(i as isize)).offset(j as isize)).r = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*A.offset(i as isize)).offset(j as isize)).i = (*A_1d.offset(
                                ((j - 1 as ::core::ffi::c_int) * N + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(WORK as *mut ::core::ffi::c_void);
    free(RWORK as *mut ::core::ffi::c_void);
    free(A_1d as *mut ::core::ffi::c_void);
    free(B_1d as *mut ::core::ffi::c_void);
    free(A_eig as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn dcplx_basis_transformation(
    mut num: ::core::ffi::c_int,
    mut trns_mat_1: *mut *mut dcomplex,
    mut mat: *mut *mut dcomplex,
    mut trns_mat_2: *mut *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut mat_1: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut mat_2: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    mat_1 = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((num + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    mat_2 = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((num + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_15586: {
        i = 0 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_15813: {
                let fresh6 = &raw mut *mat_1.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((num + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
                let fresh7 = &raw mut *mat_2.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((num + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    'port_c_scope_15587: {
        i = 0 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_15736: {
                'port_c_scope_15737: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= num {
                        'port_c_scope_15741: {
                            (*(*mat_1.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                            (*(*mat_1.offset(i as isize)).offset(j as isize)).i = 0.0f64;
                            (*(*mat_2.offset(i as isize)).offset(j as isize)).r = 0.0f64;
                            (*(*mat_2.offset(i as isize)).offset(j as isize)).i = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    matmul_dcomplex_lapack(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        num,
        num,
        num,
        trns_mat_1,
        mat,
        mat_1,
    );
    matmul_dcomplex_lapack(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        num,
        num,
        num,
        mat_1,
        trns_mat_2,
        mat_2,
    );
    'port_c_scope_15590: {
        i = 1 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_15646: {
                'port_c_scope_15647: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= num {
                        'port_c_scope_15651: {
                            *(*mat.offset(i as isize)).offset(j as isize) =
                                *(*mat_2.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15591: {
        i = 0 as ::core::ffi::c_int;
        while i <= num {
            'port_c_scope_15611: {
                free(*mat_1.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*mat_2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(mat_1 as *mut ::core::ffi::c_void);
    free(mat_2 as *mut ::core::ffi::c_void);
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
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
}

pub const Host_ID: ::core::ffi::c_int = 0;

pub const Flag_interactive: ::core::ffi::c_int = 0;

pub const printout: ::core::ffi::c_int = 0;
