// Original source: source/TRAN_Allocate_NC.c.
// /**********************************************************************
//   TRAN_Allocate_NC.c:
//
//   TRAN_Allocate_NC.c is a set of subroutines to allocate and deallocate
//   arrays used for the NEGF calculation.
//
//   TRAN_Allocate_Cregion_NC:        called from DFT
//   TRAN_Deallocate_Cregion_NC:      called from DFT
//   TRAN_Allocate_Lead_Region_NC:    called from DFT
//   TRAN_Deallocate_Lead_Region_NC:  called from DFT
//
//   Log of TRAN_Allocate_NC.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn TRAN_Allocate_Cregion_NC(
    mut mpi_comm_level1: MPI_Comm,
    mut SpinP_switch: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
) {
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(mpi_comm_level1, &raw mut myid);
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut CGlobals::NUM_c,
        &raw mut i,
    );
    CGlobals::NUM_c = 2 as ::core::ffi::c_int * CGlobals::NUM_c;
    if myid == Host_ID {
        'port_c_scope_7708: {
            printf(
                b"<TRAN_Allocate_Cregion: NUM_c=%d NUM_e=%d %d>\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::NUM_c,
                CGlobals::NUM_e[0 as ::core::ffi::c_int as usize],
                CGlobals::NUM_e[1 as ::core::ffi::c_int as usize],
            );
        }
    }
    CGlobals::SCC_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    CGlobals::SCL_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    CGlobals::SCR_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    CGlobals::HCC_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t),
    ) as *mut dcomplex;
    CGlobals::HCL_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
    CGlobals::HCR_nc = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::NUM_c as size_t)
            .wrapping_mul(CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut dcomplex;
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Deallocate_Cregion_NC(mut SpinP_switch: ::core::ffi::c_int) {
    free(CGlobals::HCR_nc as *mut ::core::ffi::c_void);
    free(CGlobals::HCL_nc as *mut ::core::ffi::c_void);
    free(CGlobals::HCC_nc as *mut ::core::ffi::c_void);
    free(CGlobals::SCR_nc as *mut ::core::ffi::c_void);
    free(CGlobals::SCL_nc as *mut ::core::ffi::c_void);
    free(CGlobals::SCC_nc as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Allocate_Lead_Region_NC(mut mpi_comm_level1: MPI_Comm) {
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut iside: ::core::ffi::c_int = 0;
    let mut num: [::core::ffi::c_int; 2] = [0; 2];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_8197: {
            printf(b"<TRAN_Allocate_Lead_Region>\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    MPI_Comm_size(mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(mpi_comm_level1, &raw mut myid);
    iside = 0 as ::core::ffi::c_int;
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        CGlobals::atomnum_e[iside as usize],
        CGlobals::WhatSpecies_e[iside as usize],
        CGlobals::Spe_Total_CNO_e[iside as usize],
        (&raw mut num as *mut ::core::ffi::c_int).offset(iside as isize) as *mut ::core::ffi::c_int,
        &raw mut i,
    );
    num[iside as usize] = 2 as ::core::ffi::c_int * num[iside as usize];
    iside = 1 as ::core::ffi::c_int;
    TRAN_Set_MP(
        0 as ::core::ffi::c_int,
        CGlobals::atomnum_e[iside as usize],
        CGlobals::WhatSpecies_e[iside as usize],
        CGlobals::Spe_Total_CNO_e[iside as usize],
        (&raw mut num as *mut ::core::ffi::c_int).offset(iside as isize) as *mut ::core::ffi::c_int,
        &raw mut i,
    );
    num[iside as usize] = 2 as ::core::ffi::c_int * num[iside as usize];
    CGlobals::NUM_e[0 as ::core::ffi::c_int as usize] = num[0 as ::core::ffi::c_int as usize];
    CGlobals::NUM_e[1 as ::core::ffi::c_int as usize] = num[1 as ::core::ffi::c_int as usize];
    CGlobals::S00_nc_e =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_7839: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_8011: {
                n2 = num[iside as usize] + 1 as ::core::ffi::c_int;
                let fresh0 = &raw mut *CGlobals::S00_nc_e.offset(iside as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(n2 as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            iside += 1;
        }
    }
    CGlobals::S01_nc_e =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_7841: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_7958: {
                n2 = num[iside as usize] + 1 as ::core::ffi::c_int;
                let fresh1 = &raw mut *CGlobals::S01_nc_e.offset(iside as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(n2 as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            iside += 1;
        }
    }
    CGlobals::H00_nc_e =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_7843: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_7905: {
                n2 = num[iside as usize] + 1 as ::core::ffi::c_int;
                let fresh2 = &raw mut *CGlobals::H00_nc_e.offset(iside as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(n2 as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            iside += 1;
        }
    }
    CGlobals::H01_nc_e =
        malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(2 as size_t))
            as *mut *mut dcomplex;
    'port_c_scope_7845: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_7849: {
                n2 = num[iside as usize] + 1 as ::core::ffi::c_int;
                let fresh3 = &raw mut *CGlobals::H01_nc_e.offset(iside as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul(n2 as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            iside += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Deallocate_Lead_Region_NC() {
    let mut iside: ::core::ffi::c_int = 0;
    'port_c_scope_8227: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_8329: {
                free(*CGlobals::S00_nc_e.offset(iside as isize) as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(CGlobals::S00_nc_e as *mut ::core::ffi::c_void);
    'port_c_scope_8229: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_8301: {
                free(*CGlobals::S01_nc_e.offset(iside as isize) as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(CGlobals::S01_nc_e as *mut ::core::ffi::c_void);
    'port_c_scope_8231: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_8273: {
                free(*CGlobals::H00_nc_e.offset(iside as isize) as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(CGlobals::H00_nc_e as *mut ::core::ffi::c_void);
    'port_c_scope_8233: {
        iside = 0 as ::core::ffi::c_int;
        while iside <= 1 as ::core::ffi::c_int {
            'port_c_scope_8244: {
                free(*CGlobals::H01_nc_e.offset(iside as isize) as *mut ::core::ffi::c_void);
            }
            iside += 1;
        }
    }
    free(CGlobals::H01_nc_e as *mut ::core::ffi::c_void);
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
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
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
