// Original source: source/TRAN_Calc_OneTransmission.c.
// /**********************************************************************
//   TRAN_Calc_OneTransmission.c:
//
//   TRAN_Calc_OneTransmission.c is a subroutine to calculate the transmission.
//
//    input: SigmaL, SigmaR, G_CC^R(w)
//    assuming w= w+i delta
//
//    Gamma(w) = i (Sigma^R(w) - Sigma^A(w))
//
//    T(w) = Trace[ Gamma_L(w) G^R(w) Gamma_R(w) G^A(w) ]
//
//    work: v1,v2  dcomplex size=nc*nc
//
//
//   Log of TRAN_Calc_OneTransmission.c:
//
//      11/Dec/2005   Released by H.Kino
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Calc_OneTransmission(
    mut nc: ::core::ffi::c_int,
    mut SigmaL_R: *mut dcomplex,
    mut SigmaL_A: *mut dcomplex,
    mut SigmaR_R: *mut dcomplex,
    mut SigmaR_A: *mut dcomplex,
    mut GC_R: *mut dcomplex,
    mut GC_A: *mut dcomplex,
    mut v1: *mut dcomplex,
    mut v2: *mut dcomplex,
    mut value: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut beta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmpr: ::core::ffi::c_double = 0.;
    let mut tmpi: ::core::ffi::c_double = 0.;
    alpha.r = 1.0f64;
    alpha.i = 0.0f64;
    beta.r = 0.0f64;
    beta.i = 0.0f64;
    'port_c_scope_8275: {
        j = 1 as ::core::ffi::c_int;
        while j <= nc {
            'port_c_scope_8472: {
                'port_c_scope_8473: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= nc {
                        'port_c_scope_8477: {
                            tmpr = -((*SigmaL_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i - (*SigmaL_A.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i);
                            tmpi = (*SigmaL_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r - (*SigmaL_A.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*SigmaL_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = tmpr;
                            (*SigmaL_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = tmpi;
                            tmpr = -((*SigmaR_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i - (*SigmaR_A.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i);
                            tmpi = (*SigmaR_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r - (*SigmaR_A.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*SigmaR_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = tmpr;
                            (*SigmaR_R.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = tmpi;
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut nc,
        &raw mut alpha,
        SigmaL_R,
        &raw mut nc,
        GC_R,
        &raw mut nc,
        &raw mut beta,
        v1,
        &raw mut nc,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut nc,
        &raw mut alpha,
        v1,
        &raw mut nc,
        SigmaR_R,
        &raw mut nc,
        &raw mut beta,
        v2,
        &raw mut nc,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut nc,
        &raw mut alpha,
        v2,
        &raw mut nc,
        GC_A,
        &raw mut nc,
        &raw mut beta,
        v1,
        &raw mut nc,
    );
    (*value).r = 0.0f64;
    (*value).i = 0.0f64;
    'port_c_scope_8281: {
        i = 1 as ::core::ffi::c_int;
        while i <= nc {
            'port_c_scope_8285: {
                (*value).r += (*v1.offset(
                    (nc * (i - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int) as isize,
                ))
                .r;
                (*value).i += (*v1.offset(
                    (nc * (i - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int) as isize,
                ))
                .i;
            }
            i += 1;
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
