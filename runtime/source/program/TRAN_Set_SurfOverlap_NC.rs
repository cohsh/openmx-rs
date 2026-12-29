// Original source: source/TRAN_Set_SurfOverlap_NC.c.
// /**********************************************************************
//   TRAN_Set_SurfOverlap_NC.c:
//
//   TRAN_Set_SurfOverlap_NC.c is a subroutine to construct H00_e, H01_e,
//   S00_e, and S01_e to make surface Green's functions
//
//   Log of TRAN_Set_SurfOverlap_NC.c:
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
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn TRAN_Set_MP(
        job: ::core::ffi::c_int,
        atomnum: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        Spe_Total_CNO: *mut ::core::ffi::c_int,
        NUM: *mut ::core::ffi::c_int,
        MP: *mut ::core::ffi::c_int,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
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
pub unsafe extern "C" fn TRAN_Set_SurfOverlap_NC(
    mut comm1: MPI_Comm,
    mut position: *mut ::core::ffi::c_char,
    mut k2: ::core::ffi::c_double,
    mut k3: ::core::ffi::c_double,
) {
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM0: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut s: ::core::ffi::c_double = 0.;
    let mut h: [::core::ffi::c_double; 10] = [0.; 10];
    let mut a00: ::core::ffi::c_double = 0.;
    let mut a11: ::core::ffi::c_double = 0.;
    let mut a01r: ::core::ffi::c_double = 0.;
    let mut a01i: ::core::ffi::c_double = 0.;
    let mut b00: ::core::ffi::c_double = 0.;
    let mut b11: ::core::ffi::c_double = 0.;
    let mut b01: ::core::ffi::c_double = 0.;
    static mut epscutoff: ::core::ffi::c_double = 1.0e-8f64;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut msg: [::core::ffi::c_char; 100] = [0; 100];
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11512: {
            direction = -(1 as ::core::ffi::c_int);
            iside = 0 as ::core::ffi::c_int;
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11515: {
            direction = 1 as ::core::ffi::c_int;
            iside = 1 as ::core::ffi::c_int;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::atomnum_e[iside as usize] + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    TRAN_Set_MP(
        1 as ::core::ffi::c_int,
        CGlobals::atomnum_e[iside as usize],
        CGlobals::WhatSpecies_e[iside as usize],
        CGlobals::Spe_Total_CNO_e[iside as usize],
        &raw mut NUM,
        MP,
    );
    NUM0 = NUM;
    NUM = 2 as ::core::ffi::c_int * NUM;
    n2 = NUM + 1 as ::core::ffi::c_int;
    'port_c_scope_9259: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 * n2 {
            'port_c_scope_11385: {
                (*(*CGlobals::S00_nc_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*CGlobals::S00_nc_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
                (*(*CGlobals::S01_nc_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*CGlobals::S01_nc_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_9260: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 * n2 {
            'port_c_scope_11317: {
                (*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
                (*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(i as isize)).r = 0.0f64;
                (*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(i as isize)).i = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_9261: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum_e[iside as usize] {
            'port_c_scope_9513: {
                wanA = *CGlobals::WhatSpecies_e[iside as usize].offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO_e[iside as usize].offset(wanA as isize);
                Anum = *MP.offset(GA_AN as isize);
                'port_c_scope_9517: {
                    LB_AN = 0 as ::core::ffi::c_int;
                    while LB_AN <= *CGlobals::FNAN_e[iside as usize].offset(GA_AN as isize) {
                        'port_c_scope_9521: {
                            GB_AN = *(*CGlobals::natn_e[iside as usize].offset(GA_AN as isize))
                                .offset(LB_AN as isize);
                            Rn = *(*CGlobals::ncn_e[iside as usize].offset(GA_AN as isize))
                                .offset(LB_AN as isize);
                            wanB = *CGlobals::WhatSpecies_e[iside as usize].offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_CNO_e[iside as usize].offset(wanB as isize);
                            Bnum = *MP.offset(GB_AN as isize);
                            l1 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            l2 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            l3 = *(*CGlobals::atv_ijk_e[iside as usize].offset(Rn as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            kRn =
                                k2 * l2 as ::core::ffi::c_double + k3 * l3 as ::core::ffi::c_double;
                            si = sin(2.0f64 * PI * kRn);
                            co = cos(2.0f64 * PI * kRn);
                            if l1 == 0 as ::core::ffi::c_int {
                                'port_c_scope_10326: {
                                    'port_c_scope_10327: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_10331: {
                                                'port_c_scope_10332: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_10336: {
                                                            (*(*CGlobals::S00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            a00 = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a11 = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01r = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01i = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b00 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b11 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b01 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a00 - si * b00;
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += co * b00 + si * a00;
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a01r - si * (a01i + b01);
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si * a01r + co * (a01i + b01);
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a11 - si * b11;
                                                            (*(*CGlobals::H00_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += co * b11 + si * a11;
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
                            if l1 == direction {
                                'port_c_scope_9536: {
                                    'port_c_scope_9537: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tnoA {
                                            'port_c_scope_9541: {
                                                'port_c_scope_9542: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tnoB {
                                                        'port_c_scope_9546: {
                                                            (*(*CGlobals::S01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            (*(*CGlobals::S01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si
                                                                * *(*(*(*(*CGlobals::OLP_e
                                                                    [iside as usize]
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            a00 = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a11 = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01r = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            a01i = *(*(*(*(*CGlobals::H_e
                                                                [iside as usize]
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b00 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b11 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            b01 = *(*(*(*(*CGlobals::iHNL_e
                                                                [iside as usize]
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(GA_AN as isize))
                                                            .offset(LB_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a00 - si * b00;
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += co * b00 + si * a00;
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a01r - si * (a01i + b01);
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += si * a01r + co * (a01i + b01);
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r += co * a11 - si * b11;
                                                            (*(*CGlobals::H01_nc_e
                                                                .offset(iside as isize))
                                                            .offset(
                                                                ((Bnum + j + NUM0
                                                                    - 1 as ::core::ffi::c_int)
                                                                    * NUM
                                                                    + (Anum + i + NUM0)
                                                                    - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i += co * b11 + si * a11;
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
                        }
                        LB_AN += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_9262: {
        i = 1 as ::core::ffi::c_int;
        while i <= NUM0 {
            'port_c_scope_9275: {
                'port_c_scope_9276: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= NUM0 {
                        'port_c_scope_9280: {
                            (*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*(*CGlobals::H00_nc_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i;
                            (*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r = (*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .r;
                            (*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(
                                ((j - 1 as ::core::ffi::c_int) * NUM + i + NUM0
                                    - 1 as ::core::ffi::c_int)
                                    as isize,
                            ))
                            .i = -(*(*CGlobals::H01_nc_e.offset(iside as isize)).offset(
                                ((i + NUM0 - 1 as ::core::ffi::c_int) * NUM + j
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
    free(MP as *mut ::core::ffi::c_void);
}
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::dcomplex;
    unsafe extern "C" {
        pub(super) static mut TRAN_output_hks: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_output_TranMain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksoutfilename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_hksfilename: [[::core::ffi::c_char; 500]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_region: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Original_Id: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Order_Lead_Side: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_grid_bound_diff: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_TKspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_integration: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_FFTE_CpyNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_Iter_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Poisson_Gpara_Scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_mixweight_H_at_boundary: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_NonSCF_bias: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_ChemP_Band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_Band2NEGF_Hartree: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut WhatSpecies_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_e: [*mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut natn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ncn_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk_e: [*mut *mut ::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin_e: [[::core::ffi::c_double; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz_e: [*mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut OLP_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut H_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut DM_e: [*mut *mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dDen_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_e: [*mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut IntNgrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_e: [[[::core::ffi::c_double; 4]; 4]; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeDensity_Grid: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodeADensity_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ElectrodedVHart_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut dDen_IntBoundary: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut VHart_Boundary_G: [*mut dcomplex; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_e: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut iLB_AN_e: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCC: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NUM_c: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_n_scf: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_omega_weight_scf: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_integ_method_scf: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_iteration_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_surfgreen_eps: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_num_poles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_ene_fix: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_div: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_square_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_ene_fix: [::core::ffi::c_int; 5];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_div: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_expandenergy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut tran_thermalarc_path_bias_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_div: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_line_path_string: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energyrange: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut tran_dos_energydiv: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_transmission_iv: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut tran_bias_apply: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tran_biasvoltage_e: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut tran_gate_voltage: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_im_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_energy_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_lower_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_upper_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Tran_bias_neq_num_energy_step: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL_e: [*mut *mut *mut *mut *mut ::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut S00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut S01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H00_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut H01_nc_e: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut SCR_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCC_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCL_nc: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut HCR_nc: *mut dcomplex;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
