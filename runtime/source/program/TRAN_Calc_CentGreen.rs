// Original source: source/TRAN_Calc_CentGreen.c.
// /**********************************************************************
//   TRAN_Calc_CentGreen.c:
//
//   TRAN_Calc_CentGreen.c is a subroutine to calculate the Green's
//   function of the central part: G(w) = ( w SCC - HCC - SigmaL -SigmaR ) ^-1
//
//   Log of TRAN_Calc_CentGreen.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn Lapack_LU_Zinverse(_: ::core::ffi::c_int, _: *mut dcomplex) -> ::core::ffi::c_int;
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
pub unsafe extern "C" fn TRAN_Calc_CentGreen(
    mut w: dcomplex,
    mut nc: ::core::ffi::c_int,
    mut sigmaL: *mut dcomplex,
    mut sigmaR: *mut dcomplex,
    mut HCC: *mut dcomplex,
    mut SCC: *mut dcomplex,
    mut GC: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_7239: {
        i = 1 as ::core::ffi::c_int;
        while i <= nc {
            'port_c_scope_7252: {
                'port_c_scope_7253: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= nc {
                        'port_c_scope_7257: {
                            (*GC.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*SCC.offset(
                                    (nc * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*SCC.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*HCC.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r
                                    - (*sigmaL.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r
                                    - (*sigmaR.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*GC.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.r * (*SCC.offset(
                                    (nc * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .i + w.i
                                    * (*SCC.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r
                                    - (*HCC.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*sigmaL.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*sigmaR.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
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
    Lapack_LU_Zinverse(nc, GC);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
