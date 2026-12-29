// Original source: source/TRAN_Deallocate_RestartFile.c.
// /**********************************************************************
//   TRAN_Deallocate_RestartFile.c:
//
//   TRAN_Deallocate_RestartFile.c is a subroutine to deallocate arrays
//   storing a lots of data of electrodes.
//
//   Log of TRAN_Deallocate_RestartFile.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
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
pub unsafe extern "C" fn TRAN_Deallocate_RestartFile(mut position: *mut ::core::ffi::c_char) {
    let mut side: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut ScaleSize_t: ::core::ffi::c_double = 0.;
    let mut SpinP_switch_t: ::core::ffi::c_int = 0;
    let mut atomnum_t: ::core::ffi::c_int = 0;
    let mut SpeciesNum_t: ::core::ffi::c_int = 0;
    let mut Max_FSNAN_t: ::core::ffi::c_int = 0;
    let mut TCpyCell_t: ::core::ffi::c_int = 0;
    let mut Matomnum_t: ::core::ffi::c_int = 0;
    let mut MatomnumF_t: ::core::ffi::c_int = 0;
    let mut MatomnumS_t: ::core::ffi::c_int = 0;
    let mut WhatSpecies_t: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Spe_Total_CNO_t: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Spe_Total_NO_t: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut FNAN_t: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut natn_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut ncn_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut atv_ijk_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut OLP_t: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut H_t: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut DM_t: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut dDen_Grid_t: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dVHart_Grid_t: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Gxyz_t: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_8428: {
            side = 0 as ::core::ffi::c_int;
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_8431: {
            side = 1 as ::core::ffi::c_int;
        }
    }
    ScaleSize_t = CGlobals::ScaleSize_e[side as usize];
    SpinP_switch_t = CGlobals::SpinP_switch_e[side as usize];
    atomnum_t = CGlobals::atomnum_e[side as usize];
    SpeciesNum_t = CGlobals::SpeciesNum_e[side as usize];
    Max_FSNAN_t = CGlobals::Max_FSNAN_e[side as usize];
    TCpyCell_t = CGlobals::TCpyCell_e[side as usize];
    Matomnum_t = CGlobals::Matomnum_e[side as usize];
    MatomnumF_t = CGlobals::MatomnumF_e[side as usize];
    MatomnumS_t = CGlobals::MatomnumS_e[side as usize];
    WhatSpecies_t = CGlobals::WhatSpecies_e[side as usize];
    Spe_Total_CNO_t = CGlobals::Spe_Total_CNO_e[side as usize];
    Spe_Total_NO_t = CGlobals::Spe_Total_NO_e[side as usize];
    FNAN_t = CGlobals::FNAN_e[side as usize];
    natn_t = CGlobals::natn_e[side as usize];
    ncn_t = CGlobals::ncn_e[side as usize];
    atv_ijk_t = CGlobals::atv_ijk_e[side as usize];
    OLP_t = CGlobals::OLP_e[side as usize];
    H_t = CGlobals::H_e[side as usize];
    DM_t = CGlobals::DM_e[side as usize];
    dDen_Grid_t = CGlobals::dDen_Grid_e[side as usize];
    dVHart_Grid_t = CGlobals::dVHart_Grid_e[side as usize];
    Gxyz_t = CGlobals::Gxyz_e[side as usize];
    'port_c_scope_7372: {
        i = 0 as ::core::ffi::c_int;
        while i < TCpyCell_t + 1 as ::core::ffi::c_int {
            'port_c_scope_8219: {
                free(*atv_ijk_t.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(atv_ijk_t as *mut ::core::ffi::c_void);
    'port_c_scope_7374: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_8010: {
                'port_c_scope_8011: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= atomnum_t {
                        'port_c_scope_8026: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_8158: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_8159: {
                                    Gc_AN = Mc_AN;
                                    Cwan = *WhatSpecies_t.offset(Gc_AN as isize);
                                    tno0 = *Spe_Total_NO_t.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_8028: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *FNAN_t.offset(Gc_AN as isize) {
                                    'port_c_scope_8047: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_8105: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_8106: {
                                                Gh_AN = *(*natn_t.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan = *WhatSpecies_t.offset(Gh_AN as isize);
                                                tno1 = *Spe_Total_NO_t.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_8049: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_8072: {
                                                    free(
                                                        *(*(*(*OLP_t.offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*OLP_t.offset(k as isize)).offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*OLP_t.offset(k as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*OLP_t.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(OLP_t as *mut ::core::ffi::c_void);
    'port_c_scope_7376: {
        k = 0 as ::core::ffi::c_int;
        while k <= SpinP_switch_t {
            'port_c_scope_7800: {
                'port_c_scope_7801: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= atomnum_t {
                        'port_c_scope_7816: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_7948: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_7949: {
                                    Gc_AN = Mc_AN;
                                    Cwan = *WhatSpecies_t.offset(Gc_AN as isize);
                                    tno0 = *Spe_Total_NO_t.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_7818: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *FNAN_t.offset(Gc_AN as isize) {
                                    'port_c_scope_7837: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_7895: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_7896: {
                                                Gh_AN = *(*natn_t.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan = *WhatSpecies_t.offset(Gh_AN as isize);
                                                tno1 = *Spe_Total_NO_t.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_7839: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_7862: {
                                                    free(
                                                        *(*(*(*H_t.offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*H_t.offset(k as isize)).offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*H_t.offset(k as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*H_t.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(H_t as *mut ::core::ffi::c_void);
    'port_c_scope_7378: {
        m = 0 as ::core::ffi::c_int;
        while m < 1 as ::core::ffi::c_int {
            'port_c_scope_7541: {
                'port_c_scope_7542: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= SpinP_switch_t {
                        'port_c_scope_7558: {
                            'port_c_scope_7559: {
                                Mc_AN = 1 as ::core::ffi::c_int;
                                while Mc_AN <= atomnum_t {
                                    'port_c_scope_7578: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_7729: {
                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_7730: {
                                                Gc_AN = Mc_AN;
                                                Cwan = *WhatSpecies_t.offset(Gc_AN as isize);
                                                tno0 = *Spe_Total_NO_t.offset(Cwan as isize);
                                            }
                                        }
                                        'port_c_scope_7580: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *FNAN_t.offset(Gc_AN as isize) {
                                                'port_c_scope_7604: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_7672: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_7673: {
                                                            Gh_AN = *(*natn_t
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *WhatSpecies_t
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *Spe_Total_NO_t
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    'port_c_scope_7606: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_7634: {
                                                                free(
                                                                    *(*(*(*(*DM_t
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*DM_t.offset(m as isize))
                                                            .offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(
                                            *(*(*DM_t.offset(m as isize)).offset(k as isize))
                                                .offset(Mc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    Mc_AN += 1;
                                }
                            }
                            free(*(*DM_t.offset(m as isize)).offset(k as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        k += 1;
                    }
                }
                free(*DM_t.offset(m as isize) as *mut ::core::ffi::c_void);
            }
            m += 1;
        }
    }
    free(DM_t as *mut ::core::ffi::c_void);
    free(dDen_Grid_t as *mut ::core::ffi::c_void);
    free(dVHart_Grid_t as *mut ::core::ffi::c_void);
    'port_c_scope_7382: {
        i = 0 as ::core::ffi::c_int;
        while i <= atomnum_t {
            'port_c_scope_7497: {
                free(*natn_t.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(natn_t as *mut ::core::ffi::c_void);
    'port_c_scope_7384: {
        i = 0 as ::core::ffi::c_int;
        while i <= atomnum_t {
            'port_c_scope_7466: {
                free(*ncn_t.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ncn_t as *mut ::core::ffi::c_void);
    free(WhatSpecies_t as *mut ::core::ffi::c_void);
    free(Spe_Total_CNO_t as *mut ::core::ffi::c_void);
    free(Spe_Total_NO_t as *mut ::core::ffi::c_void);
    free(FNAN_t as *mut ::core::ffi::c_void);
    'port_c_scope_7390: {
        k = 0 as ::core::ffi::c_int;
        while k < atomnum_t + 1 as ::core::ffi::c_int {
            'port_c_scope_7403: {
                free(*Gxyz_t.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(Gxyz_t as *mut ::core::ffi::c_void);
}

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
        pub(super) static mut TRAN_SCF_skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_analysis: ::core::ffi::c_int;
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
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut atomnum_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut TRAN_GL_Abs: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_GL_Wgt: *mut ::core::ffi::c_double;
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
