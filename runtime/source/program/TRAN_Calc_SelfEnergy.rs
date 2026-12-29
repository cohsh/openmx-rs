// Original source: source/TRAN_Calc_SelfEnergy.c.
// /**********************************************************************
//   TRAN_Calc_SelfEnergy.c:
//
//   TRAN_Calc_SelfEnergy.c is a subroutine to calculate selfenergy of the C region.
//
//    e.g., sigma_L = (w SCL-HCL) G_L(w) ( w SLC-HLC )
//
//   Log of TRAN_Calc_SelfEnergy.o
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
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
pub unsafe extern "C" fn TRAN_Calc_SelfEnergy(
    mut w: dcomplex,
    mut ne: ::core::ffi::c_int,
    mut gr: *mut dcomplex,
    mut nc: ::core::ffi::c_int,
    mut hce: *mut dcomplex,
    mut sce: *mut dcomplex,
    mut sigma: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut a: dcomplex = dcomplex { r: 0., i: 0. };
    let mut b: dcomplex = dcomplex { r: 0., i: 0. };
    let mut wSH1: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut wSH2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut wSHG: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    a.r = 1.0f64;
    a.i = 0.0f64;
    b.r = 0.0f64;
    b.i = 0.0f64;
    wSH1 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(nc as size_t)
            .wrapping_mul(ne as size_t),
    ) as *mut dcomplex;
    wSH2 = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(ne as size_t)
            .wrapping_mul(nc as size_t),
    ) as *mut dcomplex;
    wSHG = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(nc as size_t)
            .wrapping_mul(ne as size_t),
    ) as *mut dcomplex;
    'port_c_scope_8624: {
        i = 1 as ::core::ffi::c_int;
        while i <= nc {
            'port_c_scope_8950: {
                'port_c_scope_8951: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= ne {
                        'port_c_scope_8955: {
                            (*wSH1.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*sce.offset(
                                    (nc * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.i
                                    * (*sce.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*hce.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*wSH1.offset(
                                (nc * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*sce.offset(
                                    (nc * (j - 1 as ::core::ffi::c_int) + i
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.r
                                    * (*sce.offset(
                                        (nc * (j - 1 as ::core::ffi::c_int) + i
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*hce.offset(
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
    'port_c_scope_8625: {
        i = 1 as ::core::ffi::c_int;
        while i <= ne {
            'port_c_scope_8738: {
                'port_c_scope_8739: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= nc {
                        'port_c_scope_8743: {
                            (*wSH2.offset(
                                (ne * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r =
                                w.r * (*sce.offset(
                                    (nc * (i - 1 as ::core::ffi::c_int) + j
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r + w.i
                                    * (*sce.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    - (*hce.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r;
                            (*wSH2.offset(
                                (ne * (j - 1 as ::core::ffi::c_int) + i - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i =
                                w.i * (*sce.offset(
                                    (nc * (i - 1 as ::core::ffi::c_int) + j
                                        - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r - w.r
                                    * (*sce.offset(
                                        (nc * (i - 1 as ::core::ffi::c_int) + j
                                            - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .i
                                    + (*hce.offset(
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
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut ne,
        &raw mut ne,
        &raw mut a,
        wSH1,
        &raw mut nc,
        gr,
        &raw mut ne,
        &raw mut b,
        wSHG,
        &raw mut nc,
    );
    zgemm_(
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        &raw mut nc,
        &raw mut nc,
        &raw mut ne,
        &raw mut a,
        wSHG,
        &raw mut nc,
        wSH2,
        &raw mut ne,
        &raw mut b,
        sigma,
        &raw mut nc,
    );
    free(wSHG as *mut ::core::ffi::c_void);
    free(wSH2 as *mut ::core::ffi::c_void);
    free(wSH1 as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
