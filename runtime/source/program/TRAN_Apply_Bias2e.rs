// Original source: source/TRAN_Apply_Bias2e.c.
// /**********************************************************************
//   TRAN_Apply_Bias2e.c:
//
//   TRAN_Apply_Bias2e.c is a subroutine to apply source-drain voltage
//   to the electrodes.
//
//   Log of TRAN_Apply_Bias2e.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Apply_Bias2e(
    mut comm1: MPI_Comm,
    mut side: ::core::ffi::c_int,
    mut voltage: ::core::ffi::c_double,
    mut TRAN_eV2Hartree: ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut FNAN: *mut ::core::ffi::c_int,
    mut natn: *mut *mut ::core::ffi::c_int,
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3: ::core::ffi::c_int,
    mut OLP: *mut *mut *mut *mut ::core::ffi::c_double,
    mut ChemP: *mut ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut dVHart_Grid: *mut ::core::ffi::c_double,
) {
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(comm1, &raw mut myid);
    'port_c_scope_8533: {
        let mut GA_AN: ::core::ffi::c_int = 0;
        let mut wanA: ::core::ffi::c_int = 0;
        let mut tnoA: ::core::ffi::c_int = 0;
        let mut LB_AN: ::core::ffi::c_int = 0;
        let mut GB_AN: ::core::ffi::c_int = 0;
        let mut wanB: ::core::ffi::c_int = 0;
        let mut tnoB: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut myid: ::core::ffi::c_int = 0;
        MPI_Comm_rank(comm1, &raw mut myid);
        *ChemP += voltage;
        'port_c_scope_8630: {
            GA_AN = 1 as ::core::ffi::c_int;
            while GA_AN <= atomnum {
                'port_c_scope_8634: {
                    wanA = *WhatSpecies.offset(GA_AN as isize);
                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                    'port_c_scope_8637: {
                        LB_AN = 0 as ::core::ffi::c_int;
                        while LB_AN <= *FNAN.offset(GA_AN as isize) {
                            'port_c_scope_8641: {
                                GB_AN = *(*natn.offset(GA_AN as isize)).offset(LB_AN as isize);
                                wanB = *WhatSpecies.offset(GB_AN as isize);
                                tnoB = *Spe_Total_CNO.offset(wanB as isize);
                                'port_c_scope_8645: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tnoA {
                                        'port_c_scope_8649: {
                                            'port_c_scope_8650: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < tnoB {
                                                    'port_c_scope_8654: {
                                                        if SpinP_switch < 2 as ::core::ffi::c_int {
                                                            'port_c_scope_8657: {
                                                                'port_c_scope_8749: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k <= SpinP_switch {
                                                                        'port_c_scope_8753: {
                                                                            *(*(*(*(*H.offset(k as isize)).offset(GA_AN as isize))
                                                                                .offset(LB_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                += voltage
                                                                                    * *(*(*(*OLP.offset(GA_AN as isize)).offset(LB_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_8658: {
                                                                *(*(*(*(*H.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) += voltage
                                                                    * *(*(*(*OLP
                                                                        .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                *(*(*(*(*H.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(GA_AN as isize))
                                                                .offset(LB_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) += voltage
                                                                    * *(*(*(*OLP
                                                                        .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            }
                                                        }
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
    }
    'port_c_scope_8534: {
        let mut i: ::core::ffi::c_int = 0;
        'port_c_scope_8595: {
            i = 0 as ::core::ffi::c_int;
            while i < Ngrid1 * Ngrid2 * Ngrid3 {
                'port_c_scope_8599: {
                    *dVHart_Grid.offset(i as isize) += voltage;
                }
                i += 1;
            }
        }
    }
    'port_c_scope_8535: {
        let mut s_vec: [*mut ::core::ffi::c_char; 20] =
            [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
        s_vec[0 as ::core::ffi::c_int as usize] =
            b"left\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        s_vec[1 as ::core::ffi::c_int as usize] =
            b"right\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
        if myid == Host_ID {
            'port_c_scope_8541: {
                printf(
                    b"  add voltage =%8.4f (eV) to the %5s lead: new ChemP (eV): %8.4f\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    voltage * TRAN_eV2Hartree,
                    s_vec[side as usize],
                    *ChemP * TRAN_eV2Hartree,
                );
            }
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
