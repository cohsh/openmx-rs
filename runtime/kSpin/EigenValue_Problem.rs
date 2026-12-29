// Original source: source/EigenValue_Problem.c, compiled without -DSIGMAEK.
// /**********************************************************************
//
//  **********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn FermiLoop();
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
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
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

pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;

#[no_mangle]
pub unsafe extern "C" fn EigenValue_Problem(
    mut k1: ::core::ffi::c_double,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
    mut calc_switch: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut ja: ::core::ffi::c_int = 0;
    let mut jb: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut F_TNumOrbs: ::core::ffi::c_int = 0;
    let mut n_NC: ::core::ffi::c_int = 0;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ko1: ::core::ffi::c_double = 0.;
    let mut sum_r0: ::core::ffi::c_double = 0.;
    let mut sum_i0: ::core::ffi::c_double = 0.;
    let mut sum_r1: ::core::ffi::c_double = 0.;
    let mut sum_i1: ::core::ffi::c_double = 0.;
    let mut sum_r00: ::core::ffi::c_double = 0.;
    let mut sum_i00: ::core::ffi::c_double = 0.;
    let mut sum_r01: ::core::ffi::c_double = 0.;
    let mut sum_i01: ::core::ffi::c_double = 0.;
    let mut sum_r10: ::core::ffi::c_double = 0.;
    let mut sum_i10: ::core::ffi::c_double = 0.;
    let mut sum_r11: ::core::ffi::c_double = 0.;
    let mut sum_i11: ::core::ffi::c_double = 0.;
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut RedumA: ::core::ffi::c_double = 0.;
    let mut RedumB: ::core::ffi::c_double = 0.;
    let mut RedumC: ::core::ffi::c_double = 0.;
    let mut ImdumA: ::core::ffi::c_double = 0.;
    let mut ImdumB: ::core::ffi::c_double = 0.;
    let mut ImdumC: ::core::ffi::c_double = 0.;
    let mut ImdumD: ::core::ffi::c_double = 0.;
    let mut Redum2A: ::core::ffi::c_double = 0.;
    let mut Redum2B: ::core::ffi::c_double = 0.;
    let mut Redum2C: ::core::ffi::c_double = 0.;
    let mut Imdum2D: ::core::ffi::c_double = 0.;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndw: [::core::ffi::c_double; 2] = [0.; 2];
    let mut theta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut phi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut MPF: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    MPF = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_9941: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= CGlobals::atomnum {
            'port_c_scope_12646: {
                *MPF.offset(i1 as isize) = Anum;
                Anum += *CGlobals::Total_NumOrbs.offset(i1 as isize);
            }
            i1 += 1;
        }
    }
    n = Anum - 1 as ::core::ffi::c_int;
    F_TNumOrbs = Anum + 2 as ::core::ffi::c_int;
    n_NC = 2 as ::core::ffi::c_int * Anum + 2 as ::core::ffi::c_int;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n_NC as size_t),
    ) as *mut ::core::ffi::c_double;
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n_NC as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_9947: {
        j = 0 as ::core::ffi::c_int;
        while j < n_NC {
            'port_c_scope_12576: {
                let fresh0 = &raw mut *H.offset(j as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n_NC as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(F_TNumOrbs as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_9949: {
        i = 0 as ::core::ffi::c_int;
        while i < F_TNumOrbs {
            'port_c_scope_12537: {
                let fresh1 = &raw mut *S.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(F_TNumOrbs as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n_NC as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_9951: {
        j = 0 as ::core::ffi::c_int;
        while j < n_NC {
            'port_c_scope_12498: {
                let fresh2 = &raw mut *C.offset(j as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n_NC as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    'port_c_scope_9952: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_12417: {
                'port_c_scope_12418: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_12422: {
                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).r = 0.0f64;
                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).i = 0.0f64;
                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).r = 0.0f64;
                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).i = 0.0f64;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_9953: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= n {
            'port_c_scope_12366: {
                'port_c_scope_12367: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= n {
                        'port_c_scope_12371: {
                            (*(*S.offset(i1 as isize)).offset(j1 as isize)).r = 0.0f64;
                            (*(*S.offset(i1 as isize)).offset(j1 as isize)).i = 0.0f64;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    'port_c_scope_9954: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_11566: {
                tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                Anum = *MPF.offset(GA_AN as isize);
                'port_c_scope_11569: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_11573: {
                            GB_AN =
                                *(*CGlobals::natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(GA_AN as isize)).offset(LB_AN as isize);
                            tnoB = *CGlobals::Total_NumOrbs.offset(GB_AN as isize);
                            Bnum = *MPF.offset(GB_AN as isize);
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
                            'port_c_scope_11584: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 < tnoA {
                                    'port_c_scope_11588: {
                                        ia = Anum + i1;
                                        ib = Anum + i1 + n;
                                        'port_c_scope_11591: {
                                            j1 = 0 as ::core::ffi::c_int;
                                            while j1 < tnoB {
                                                'port_c_scope_11595: {
                                                    ja = Bnum + j1;
                                                    jb = Bnum + j1 + n;
                                                    (*(*S.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1) as isize))
                                                    .r += co
                                                        * *(*(*(*CGlobals::OLP
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*S.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1) as isize))
                                                    .i += si
                                                        * *(*(*(*CGlobals::OLP
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*H.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1) as isize))
                                                    .r += co
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        - si * *(*(*(*(*CGlobals::iHks.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*H.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1) as isize))
                                                    .i += si
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        + co * *(*(*(*(*CGlobals::iHks.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*H.offset((Anum + i1 + n) as isize))
                                                        .offset((Bnum + j1 + n) as isize))
                                                    .r += co
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        - si * *(*(*(*(*CGlobals::iHks.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*H.offset((Anum + i1 + n) as isize))
                                                        .offset((Bnum + j1 + n) as isize))
                                                    .i += si
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        + co * *(*(*(*(*CGlobals::iHks.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    (*(*H.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1 + n) as isize))
                                                    .r += co
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        - si * (*(*(*(*(*CGlobals::Hks.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                            + *(*(*(*(*CGlobals::iHks.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i1 as isize))
                                                            .offset(j1 as isize));
                                                    (*(*H.offset((Anum + i1) as isize))
                                                        .offset((Bnum + j1 + n) as isize))
                                                    .i += si
                                                        * *(*(*(*(*CGlobals::Hks.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                        + co * (*(*(*(*(*CGlobals::Hks.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                            + *(*(*(*(*CGlobals::iHks.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i1 as isize))
                                                            .offset(j1 as isize));
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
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
    'port_c_scope_9955: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= n {
            'port_c_scope_11482: {
                'port_c_scope_11483: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= n {
                        'port_c_scope_11487: {
                            (*(*H.offset((j1 + n) as isize)).offset(i1 as isize)).r =
                                (*(*H.offset(i1 as isize)).offset((j1 + n) as isize)).r;
                            (*(*H.offset((j1 + n) as isize)).offset(i1 as isize)).i =
                                -(*(*H.offset(i1 as isize)).offset((j1 + n) as isize)).i;
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    let mut fsize: ::core::ffi::c_int = n;
    let mut fsize2: ::core::ffi::c_int = 2 as ::core::ffi::c_int * fsize;
    let mut matrix1: *mut dcomplex = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    let mut matrix2: *mut dcomplex = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    let mut matrix3: *mut dcomplex = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(fsize2 as size_t)
            .wrapping_mul(fsize2 as size_t),
    ) as *mut dcomplex;
    let mut rwork: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((3 as ::core::ffi::c_int * fsize2 - 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut itype: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut lwork: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut info: ::core::ffi::c_int = 0;
    let mut opt: dcomplex = dcomplex { r: 0., i: 0. };
    zhegv_(
        &raw mut itype,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut fsize2,
        matrix1,
        &raw mut fsize2,
        matrix2,
        &raw mut fsize2,
        ko.offset(1 as ::core::ffi::c_int as isize),
        &raw mut opt,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    lwork = opt.r as ::core::ffi::c_int;
    let mut work: *mut dcomplex =
        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(lwork as size_t))
            as *mut dcomplex;
    let mut zero: dcomplex = dcomplex {
        r: 0.0f64,
        i: 0.0f64,
    };
    'port_c_scope_9970: {
        i1 = 1 as ::core::ffi::c_int;
        while i1 <= fsize2 {
            'port_c_scope_11388: {
                'port_c_scope_11389: {
                    j1 = 1 as ::core::ffi::c_int;
                    while j1 <= fsize2 {
                        'port_c_scope_11393: {
                            *matrix1.offset(
                                (i1 - 1 as ::core::ffi::c_int
                                    + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                    as isize,
                            ) = *(*H.offset(i1 as isize)).offset(j1 as isize);
                        }
                        j1 += 1;
                    }
                }
            }
            i1 += 1;
        }
    }
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_11187: {
            'port_c_scope_11327: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= fsize2 {
                    'port_c_scope_11331: {
                        'port_c_scope_11332: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= fsize2 {
                                'port_c_scope_11336: {
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }
        }
    } else {
        'port_c_scope_11188: {
            'port_c_scope_11189: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= fsize {
                    'port_c_scope_11193: {
                        'port_c_scope_11194: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= fsize {
                                'port_c_scope_11198: {
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2)
                                            as isize,
                                    ) = zero;
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    ) = zero;
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2)
                                            as isize,
                                    ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }
        }
    }
    zhegv_(
        &raw mut itype,
        b"V\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut fsize2,
        matrix1,
        &raw mut fsize2,
        matrix2,
        &raw mut fsize2,
        ko.offset(1 as ::core::ffi::c_int as isize),
        work,
        &raw mut lwork,
        rwork,
        &raw mut info,
    );
    'port_c_scope_9973: {
        l = 1 as ::core::ffi::c_int;
        while l <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_11112: {
                ko1 = (*ko.offset(l as isize) - CGlobals::ChemP) * eV2Hartree;
                *CGlobals::EIGEN.offset(l as isize) = ko1;
            }
            l += 1;
        }
    }
    if calc_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_10686: {
            'port_c_scope_10687: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= fsize {
                    'port_c_scope_10972: {
                        'port_c_scope_10973: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= fsize {
                                'port_c_scope_10977: {
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2)
                                            as isize,
                                    ) = zero;
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (j1 - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    ) = zero;
                                    *matrix2.offset(
                                        (i1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (j1 - 1 as ::core::ffi::c_int + fsize) * fsize2)
                                            as isize,
                                    ) = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                }
                                j1 += 1;
                            }
                        }
                    }
                    i1 += 1;
                }
            }
            let mut alpha: dcomplex = dcomplex {
                r: 1.0f64,
                i: 0.0f64,
            };
            let mut beta: dcomplex = zero;
            zgemm_(
                b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut fsize2,
                &raw mut CGlobals::l_max,
                &raw mut fsize2,
                &raw mut alpha,
                matrix2,
                &raw mut fsize2,
                matrix1,
                &raw mut fsize2,
                &raw mut beta,
                matrix3,
                &raw mut fsize2,
            );
            'port_c_scope_10690: {
                l = CGlobals::l_min;
                while l <= CGlobals::l_max {
                    'port_c_scope_10694: {
                        'port_c_scope_10695: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= fsize {
                                'port_c_scope_10699: {
                                    let mut v1a: dcomplex = *matrix1.offset(
                                        (j1 - 1 as ::core::ffi::c_int
                                            + (l - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    );
                                    let mut v2a: dcomplex = *matrix3.offset(
                                        (j1 - 1 as ::core::ffi::c_int
                                            + (l - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    );
                                    let mut v1b: dcomplex = *matrix1.offset(
                                        (j1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (l - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    );
                                    let mut v2b: dcomplex = *matrix3.offset(
                                        (j1 - 1 as ::core::ffi::c_int
                                            + fsize
                                            + (l - 1 as ::core::ffi::c_int) * fsize2)
                                            as isize,
                                    );
                                    (*(*C.offset(l as isize)).offset(j1 as isize)).r =
                                        v1a.r * v2a.r + v1a.i * v2a.i;
                                    (*(*C.offset((l + fsize) as isize))
                                        .offset((j1 + fsize) as isize))
                                    .r = v1b.r * v2b.r + v1b.i * v2b.i;
                                    (*(*C.offset(l as isize)).offset((j1 + fsize) as isize)).r =
                                        v1a.r * v2b.r + v1a.i * v2b.i;
                                    (*(*C.offset(l as isize)).offset((j1 + fsize) as isize)).i =
                                        v1a.r * v2b.i - v1a.i * v2b.r;
                                }
                                j1 += 1;
                            }
                        }
                    }
                    l += 1;
                }
            }
        }
    }
    free(rwork as *mut ::core::ffi::c_void);
    free(matrix1 as *mut ::core::ffi::c_void);
    free(matrix2 as *mut ::core::ffi::c_void);
    free(matrix3 as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    if calc_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_10100: {
            'port_c_scope_10101: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10459: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        'port_c_scope_10461: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 <= tnoA {
                                'port_c_scope_10465: {
                                    if CGlobals::mode
                                        == ::core::mem::transmute::<
                                            Option<unsafe extern "C" fn() -> ()>,
                                            Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
                                        >(Some(
                                            FermiLoop,
                                        ))
                                    {
                                        'port_c_scope_10468: {
                                            'port_c_scope_10516: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1 < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_10520: {
                                                        *(*(*(*CGlobals::Data_MulP
                                                            .offset(j1 as isize))
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize) = 0.0f64;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_10469: {
                                            'port_c_scope_10470: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < CGlobals::l_cal {
                                                    'port_c_scope_10474: {
                                                        'port_c_scope_10475: {
                                                            j1 = 0 as ::core::ffi::c_int;
                                                            while j1 < 4 as ::core::ffi::c_int {
                                                                'port_c_scope_10479: {
                                                                    *(*(*(*CGlobals::Data_MulP
                                                                        .offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(i1 as isize) = 0.0f64;
                                                                }
                                                                j1 += 1;
                                                            }
                                                        }
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    GA_AN += 1;
                }
            }
            'port_c_scope_10102: {
                GA_AN = 1 as ::core::ffi::c_int;
                while GA_AN <= CGlobals::atomnum {
                    'port_c_scope_10106: {
                        tnoA = *CGlobals::Total_NumOrbs.offset(GA_AN as isize);
                        'port_c_scope_10108: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < tnoA {
                                'port_c_scope_10112: {
                                    let mut ia: ::core::ffi::c_int =
                                        *MPF.offset(GA_AN as isize) + i1;
                                    'port_c_scope_10114: {
                                        l = CGlobals::l_min;
                                        while l <= CGlobals::l_max {
                                            'port_c_scope_10118: {
                                                if CGlobals::mode == ::core::mem::transmute::<
                                                    Option<unsafe extern "C" fn() -> ()>,
                                                    Option<
                                                        unsafe extern "C" fn()
                                                            -> ::core::ffi::c_int,
                                                    >,
                                                >(
                                                    Some(FermiLoop)
                                                ) {
                                                    'port_c_scope_10121: {
                                                        if l == CGlobals::Nband
                                                            [0 as ::core::ffi::c_int as usize]
                                                        {
                                                            'port_c_scope_10283: {
                                                                *(*(*(*CGlobals::Data_MulP.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(i1 as isize) = (*(*C
                                                                    .offset(l as isize))
                                                                .offset(ia as isize))
                                                                .r;
                                                                *(*(*(*CGlobals::Data_MulP.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(i1 as isize) = (*(*C
                                                                    .offset((l + fsize) as isize))
                                                                .offset((ia + fsize) as isize))
                                                                .r;
                                                                *(*(*(*CGlobals::Data_MulP.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(i1 as isize) = (*(*C
                                                                    .offset(l as isize))
                                                                .offset((ia + fsize) as isize))
                                                                .r;
                                                                *(*(*(*CGlobals::Data_MulP.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(i1 as isize) = -(*(*C
                                                                    .offset(l as isize))
                                                                .offset((ia + fsize) as isize))
                                                                .i;
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_10122: {
                                                        *(*(*(*CGlobals::Data_MulP.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize) = (*(*C
                                                            .offset(l as isize))
                                                        .offset(ia as isize))
                                                        .r;
                                                        *(*(*(*CGlobals::Data_MulP.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize) = (*(*C
                                                            .offset((l + fsize) as isize))
                                                        .offset((ia + fsize) as isize))
                                                        .r;
                                                        *(*(*(*CGlobals::Data_MulP.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize) = (*(*C
                                                            .offset(l as isize))
                                                        .offset((ia + fsize) as isize))
                                                        .r;
                                                        *(*(*(*CGlobals::Data_MulP.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize) = -(*(*C
                                                            .offset(l as isize))
                                                        .offset((ia + fsize) as isize))
                                                        .i;
                                                    }
                                                }
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                    }
                    GA_AN += 1;
                }
            }
        }
    }
    free(MPF as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_9983: {
        i = 0 as ::core::ffi::c_int;
        while i < F_TNumOrbs {
            'port_c_scope_10063: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    'port_c_scope_9985: {
        j = 0 as ::core::ffi::c_int;
        while j < n_NC {
            'port_c_scope_10033: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_9987: {
        j = 0 as ::core::ffi::c_int;
        while j < n_NC {
            'port_c_scope_10001: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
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
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
}
