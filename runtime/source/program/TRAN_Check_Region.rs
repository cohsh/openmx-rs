// Original source: source/TRAN_Check_Region.c.
// /**********************************************************************
//   TRAN_Check_Region.c:
//
//   TRAN_Check_Region.c is a subroutine to check whether the system
//   is set up properly or not.
//
//    output: none
//    return value:  1 = OK
//                   0 = NG
//
//    purpose:
//    to confirm that ...|L1|L|C|R|R1|...  has no overlapping PAO over
//    the nearest neighboring region.
//
//   Log of TRAN_Check_Region.o
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
pub unsafe extern "C" fn TRAN_Check_Region(
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Atom_Cut1: *mut ::core::ffi::c_double,
    mut Gxyz: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut ct_BN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut rcutB: ::core::ffi::c_double = 0.;
    let mut rcutAB: ::core::ffi::c_double = 0.;
    let mut ix: ::core::ffi::c_int = 0;
    let mut iy: ::core::ffi::c_int = 0;
    let mut iz: ::core::ffi::c_int = 0;
    let mut nz: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut ny: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut iregion: ::core::ffi::c_int = 0;
    let mut A: [::core::ffi::c_double; 4] = [0.; 4];
    let mut B: [::core::ffi::c_double; 4] = [0.; 4];
    let mut diff: [::core::ffi::c_double; 4] = [0.; 4];
    let mut len: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut regionstr: [*mut ::core::ffi::c_char; 2] = [
        b"region L\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"region R\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut error: ::core::ffi::c_int = 0;
    error = 0 as ::core::ffi::c_int;

    'port_c_scope_3530: {
        ct_AN = 1 as ::core::ffi::c_int;
        'lastproc: while ct_AN <= atomnum {
            'port_c_scope_3545: {
                if *CGlobals::TRAN_region.offset(ct_AN as isize) % 10 as ::core::ffi::c_int
                    == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_3548: {
                        wanA = *WhatSpecies.offset(ct_AN as isize);
                        rcutA = *Spe_Atom_Cut1.offset(wanA as isize);
                        'port_c_scope_3551: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= 3 as ::core::ffi::c_int {
                                'port_c_scope_4009: {
                                    A[i as usize] =
                                        *(*Gxyz.offset(ct_AN as isize)).offset(i as isize);
                                }
                                i += 1;
                            }
                        }

                        'port_c_scope_3552: {
                            ct_BN = 1 as ::core::ffi::c_int;
                            while ct_BN <= atomnum {
                                'port_c_scope_3556: {
                                    if *CGlobals::TRAN_region.offset(ct_BN as isize)
                                        % 10 as ::core::ffi::c_int
                                        == 2 as ::core::ffi::c_int
                                        || *CGlobals::TRAN_region.offset(ct_BN as isize)
                                            % 10 as ::core::ffi::c_int
                                            == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_3559: {
                                            if *CGlobals::TRAN_region.offset(ct_BN as isize)
                                                % 10 as ::core::ffi::c_int
                                                == 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_3959: {
                                                    ix = -(1 as ::core::ffi::c_int);
                                                    iregion = 0 as ::core::ffi::c_int;
                                                }
                                            }
                                            if *CGlobals::TRAN_region.offset(ct_BN as isize)
                                                % 10 as ::core::ffi::c_int
                                                == 3 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_3939: {
                                                    ix = 1 as ::core::ffi::c_int;
                                                    iregion = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            wanB = *WhatSpecies.offset(ct_BN as isize);
                                            rcutB = *Spe_Atom_Cut1.offset(wanB as isize);
                                            rcutAB = rcutA + rcutB;

                                            'port_c_scope_3565: {
                                                iy = -ny;
                                                while iy <= ny {
                                                    'port_c_scope_3569: {
                                                        'port_c_scope_3570: {
                                                            iz = -nz;
                                                            while iz <= nz {
                                                                'port_c_scope_3574: {
                                                                    'port_c_scope_3575: {
                                                                        i = 1 as ::core::ffi::c_int;
                                                                        while i <= 3
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_3809: {
                                                                                B[i as usize] = *(*Gxyz.offset(ct_BN as isize))
                                            .offset(i as isize)
                                            + CGlobals::tv_e[iregion as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                [i as usize]
                                                * ix as ::core::ffi::c_double
                                            + CGlobals::tv_e[iregion as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                [i as usize]
                                                * iy as ::core::ffi::c_double
                                            + CGlobals::tv_e[iregion as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                [i as usize]
                                                * iz as ::core::ffi::c_double;
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_3576: {
                                                                        i = 1 as ::core::ffi::c_int;
                                                                        while i <= 3
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_3777: {
                                                                                diff[i as usize] = A
                                                                                    [i as usize]
                                                                                    - B[i as usize];
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    len = sqrt(
                                diff[1 as ::core::ffi::c_int as usize]
                                    * diff[1 as ::core::ffi::c_int as usize]
                                    + diff[2 as ::core::ffi::c_int as usize]
                                        * diff[2 as ::core::ffi::c_int as usize]
                                    + diff[3 as ::core::ffi::c_int as usize]
                                        * diff[3 as ::core::ffi::c_int as usize],
                            );
                                                                    if len <= rcutAB {
                                                                        'port_c_scope_3580: {
                                                                            'port_c_scope_3581: {
                                                                                let mut BohrR: ::core::ffi::c_double = 0.;
                                                                                BohrR =
                                                                                    0.529177249f64;
                                                                                printf(
                                        b"A: %15.12f %15.12f %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        A[1 as ::core::ffi::c_int as usize] * BohrR,
                                        A[2 as ::core::ffi::c_int as usize] * BohrR,
                                        A[3 as ::core::ffi::c_int as usize] * BohrR,
                                    );
                                                                                printf(
                                        b"B: %15.12f %15.12f %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        B[1 as ::core::ffi::c_int as usize] * BohrR,
                                        B[2 as ::core::ffi::c_int as usize] * BohrR,
                                        B[3 as ::core::ffi::c_int as usize] * BohrR,
                                    );
                                                                                printf(
                                        b"   ix=%2d iy=%2d iz=%2d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        ix,
                                        iy,
                                        iz,
                                    );
                                                                            }
                                                                            printf(
                                    b"\n\nTRAN_Check_Region()\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                                                            printf(
                                    b"\nThe length between atomA=%d(region C) and atomB=%d(%s) is too short for the transport calculation.\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    ct_AN,
                                    ct_BN,
                                    regionstr[iregion as usize],
                                );
                                                                            printf(
                                    b"distance=%lf rcutA=%lf rcutB=%lf\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    len,
                                    rcutA,
                                    rcutB,
                                );
                                                                            error = 1 as ::core::ffi::c_int;
                                                                            break 'lastproc;
                                                                        }
                                                                    }
                                                                }
                                                                iz += 1;
                                                            }
                                                        }
                                                    }
                                                    iy += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                ct_BN += 1;
                            }
                        }
                    }
                }
            }
            ct_AN += 1;
        }
    }

    if error != 0 {
        'port_c_scope_3534: {
            return 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_3535: {
            return 1 as ::core::ffi::c_int;
        }
    };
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
