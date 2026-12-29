// Original source: source/TRAN_Calc_CentGreenLesser.c.
// /**********************************************************************
//   TRAN_Calc_CentGreenLesser.c:
//
//   TRAN_Calc_CentGreenLesser.c is a subroutine to calculate the lesser
//   Green's function of the central part.
//
//   Log of TRAN_Calc_CentGreenLesser.c:
//
//      24/July/2008  Released by H. Kino and T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_CentGreenLesser(
    mut w: dcomplex,
    mut ChemP_e: *mut ::core::ffi::c_double,
    mut nc: ::core::ffi::c_int,
    mut Order_Lead_Side: *mut ::core::ffi::c_int,
    mut SigmaL: *mut dcomplex,
    mut SigmaR: *mut dcomplex,
    mut GC: *mut dcomplex,
    mut HCCk: *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut v1: *mut dcomplex,
    mut v2: *mut dcomplex,
    mut Gless: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp: dcomplex = dcomplex { r: 0., i: 0. };
    alpha.r = 1.0f64;
    alpha.i = 0.0f64;
    beta.r = 0.0f64;
    beta.i = 0.0f64;
    if *Order_Lead_Side.offset(1 as ::core::ffi::c_int as isize) == 0 as ::core::ffi::c_int {
        'port_c_scope_7487: {
            'port_c_scope_7642: {
                i = 1 as ::core::ffi::c_int;
                while i <= nc {
                    'port_c_scope_7646: {
                        'port_c_scope_7647: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= nc {
                                'port_c_scope_7651: {
                                    (*v1.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*SigmaL.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (*SigmaL.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                                    (*v1.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = (*SigmaL.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i + (*SigmaL.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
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
        }
    } else {
        'port_c_scope_7488: {
            'port_c_scope_7489: {
                i = 1 as ::core::ffi::c_int;
                while i <= nc {
                    'port_c_scope_7493: {
                        'port_c_scope_7494: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= nc {
                                'port_c_scope_7498: {
                                    (*v1.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r = (*SigmaR.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r - (*SigmaR.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                                    (*v1.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i = (*SigmaR.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i + (*SigmaR.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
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
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut nc,
        &raw mut alpha,
        GC,
        &raw mut nc,
        v1,
        &raw mut nc,
        &raw mut beta,
        v2,
        &raw mut nc,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut nc,
        &raw mut alpha,
        v2,
        &raw mut nc,
        GC,
        &raw mut nc,
        &raw mut beta,
        Gless,
        &raw mut nc,
    );
    'port_c_scope_7266: {
        i = 1 as ::core::ffi::c_int;
        while i <= nc {
            'port_c_scope_7270: {
                'port_c_scope_7271: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= nc {
                        'port_c_scope_7275: {
                            ctmp.r = (*Gless.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r / (2.0f64 * PI);
                            ctmp.i = (*Gless.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i / (2.0f64 * PI);
                            (*Gless.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = -ctmp.i;
                            (*Gless.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = ctmp.r;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
