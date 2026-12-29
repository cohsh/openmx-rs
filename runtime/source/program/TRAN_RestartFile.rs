// Original source: source/TRAN_RestartFile.c.
// /**********************************************************************
//   TRAN_RestartFile.c:
//
//   TRAN_RestartFile.c is a subroutine to save and load data to
//   restart without input file from RestartFileDFT.c.
//
//   Log of RestartFile.c:
//
//      11/Dec/2005   Released by H. Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn TRAN_Output_HKS(fileHKS: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
pub type _IO_lock_t = ();
pub type FILE = _IO_FILE;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const print_stdout: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn TRAN_Input_HKS(
    mut comm1: MPI_Comm,
    mut fileHKS: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i_vec: [::core::ffi::c_int; 100] = [0; 100];
    let mut i2_vec: [::core::ffi::c_int; 2] = [0; 2];
    let mut d_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut i: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size: ::core::ffi::c_int = 0;
    let mut ia_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        printf(b"<TRAN_Input_HKS>\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fflush(CGlobals::stdout);
    fp = fopen(fileHKS, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_9894: {
            printf(
                b"can not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                fileHKS,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    fread(
        &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        2 as size_t,
        fp,
    );
    fread(
        &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        12 as size_t,
        fp,
    );
    i = 0 as ::core::ffi::c_int;
    let fresh0 = i;
    i = i + 1;
    CGlobals::SpinP_switch_t = i_vec[fresh0 as usize];
    let fresh1 = i;
    i = i + 1;
    CGlobals::atomnum_t = i_vec[fresh1 as usize];
    let fresh2 = i;
    i = i + 1;
    CGlobals::SpeciesNum_t = i_vec[fresh2 as usize];
    let fresh3 = i;
    i = i + 1;
    CGlobals::Max_FSNAN_t = i_vec[fresh3 as usize];
    let fresh4 = i;
    i = i + 1;
    CGlobals::TCpyCell_t = i_vec[fresh4 as usize];
    let fresh5 = i;
    i = i + 1;
    CGlobals::Matomnum_t = i_vec[fresh5 as usize];
    let fresh6 = i;
    i = i + 1;
    CGlobals::MatomnumF_t = i_vec[fresh6 as usize];
    let fresh7 = i;
    i = i + 1;
    CGlobals::MatomnumS_t = i_vec[fresh7 as usize];
    let fresh8 = i;
    i = i + 1;
    CGlobals::Ngrid1_t = i_vec[fresh8 as usize];
    let fresh9 = i;
    i = i + 1;
    CGlobals::Ngrid2_t = i_vec[fresh9 as usize];
    let fresh10 = i;
    i = i + 1;
    CGlobals::Ngrid3_t = i_vec[fresh10 as usize];
    let fresh11 = i;
    i = i + 1;
    CGlobals::Num_Cells0_t = i_vec[fresh11 as usize];
    d_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (3 as ::core::ffi::c_int * (CGlobals::atomnum_t + 1 as ::core::ffi::c_int)
                + 100 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    CGlobals::Gxyz_t = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_7756: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::atomnum_t + 1 as ::core::ffi::c_int {
            'port_c_scope_9695: {
                let fresh12 = &raw mut *CGlobals::Gxyz_t.offset(k as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            k += 1;
        }
    }
    fread(
        d_vec as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        (19 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int
            + 3 as ::core::ffi::c_int * CGlobals::atomnum_t
            + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    i = 0 as ::core::ffi::c_int;
    let fresh13 = i;
    i = i + 1;
    CGlobals::ScaleSize_t = *d_vec.offset(fresh13 as isize);
    'port_c_scope_7760: {
        j = 1 as ::core::ffi::c_int;
        while j <= 3 as ::core::ffi::c_int {
            'port_c_scope_9623: {
                'port_c_scope_9624: {
                    k = 1 as ::core::ffi::c_int;
                    while k <= 3 as ::core::ffi::c_int {
                        'port_c_scope_9628: {
                            let fresh14 = i;
                            i = i + 1;
                            CGlobals::tv_t[j as usize][k as usize] =
                                *d_vec.offset(fresh14 as isize);
                        }
                        k += 1;
                    }
                }
            }
            j += 1;
        }
    }
    'port_c_scope_7761: {
        j = 1 as ::core::ffi::c_int;
        while j <= 3 as ::core::ffi::c_int {
            'port_c_scope_9581: {
                'port_c_scope_9582: {
                    k = 1 as ::core::ffi::c_int;
                    while k <= 3 as ::core::ffi::c_int {
                        'port_c_scope_9586: {
                            let fresh15 = i;
                            i = i + 1;
                            CGlobals::gtv_t[j as usize][k as usize] =
                                *d_vec.offset(fresh15 as isize);
                        }
                        k += 1;
                    }
                }
            }
            j += 1;
        }
    }
    'port_c_scope_7762: {
        j = 1 as ::core::ffi::c_int;
        while j <= 3 as ::core::ffi::c_int {
            'port_c_scope_9557: {
                let fresh16 = i;
                i = i + 1;
                CGlobals::Grid_Origin_t[j as usize] = *d_vec.offset(fresh16 as isize);
            }
            j += 1;
        }
    }
    'port_c_scope_7763: {
        k = 1 as ::core::ffi::c_int;
        while k <= CGlobals::atomnum_t {
            'port_c_scope_9516: {
                'port_c_scope_9517: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_9521: {
                            let fresh17 = i;
                            i = i + 1;
                            *(*CGlobals::Gxyz_t.offset(k as isize)).offset(j as isize) =
                                *d_vec.offset(fresh17 as isize);
                        }
                        j += 1;
                    }
                }
            }
            k += 1;
        }
    }
    let fresh18 = i;
    i = i + 1;
    CGlobals::ChemP_t = *d_vec.offset(fresh18 as isize);
    free(d_vec as *mut ::core::ffi::c_void);
    CGlobals::WhatSpecies_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::WhatSpecies_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    CGlobals::Spe_Total_CNO_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum_t as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::Spe_Total_CNO_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        CGlobals::SpeciesNum_t as size_t,
        fp,
    );
    CGlobals::Spe_Total_NO_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum_t as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::Spe_Total_NO_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        CGlobals::SpeciesNum_t as size_t,
        fp,
    );
    CGlobals::FNAN_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fread(
        CGlobals::FNAN_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        (CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t,
        fp,
    );
    size1 = (CGlobals::Max_FSNAN_t as ::core::ffi::c_double * CGlobals::ScaleSize_t
        + 1 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    CGlobals::natn_t = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_7777: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum_t {
            'port_c_scope_9256: {
                let fresh19 = &raw mut *CGlobals::natn_t.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
                fread(
                    *CGlobals::natn_t.offset(i as isize) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    size1 as size_t,
                    fp,
                );
            }
            i += 1;
        }
    }
    CGlobals::ncn_t = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_7779: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum_t {
            'port_c_scope_9196: {
                let fresh20 = &raw mut *CGlobals::ncn_t.offset(i as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(size1 as size_t),
                ) as *mut ::core::ffi::c_int;
                fread(
                    *CGlobals::ncn_t.offset(i as isize) as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    size1 as size_t,
                    fp,
                );
            }
            i += 1;
        }
    }
    size1 = (CGlobals::TCpyCell_t + 1 as ::core::ffi::c_int) * 4 as ::core::ffi::c_int;
    ia_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(size1 as size_t),
    ) as *mut ::core::ffi::c_int;
    id = 0 as ::core::ffi::c_int;
    fread(
        ia_vec as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        size1 as size_t,
        fp,
    );
    CGlobals::atv_ijk_t = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_7785: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell_t + 1 as ::core::ffi::c_int {
            'port_c_scope_9084: {
                let fresh21 = &raw mut *CGlobals::atv_ijk_t.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_9086: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_9090: {
                            let fresh22 = id;
                            id = id + 1;
                            *(*CGlobals::atv_ijk_t.offset(i as isize)).offset(j as isize) =
                                *ia_vec.offset(fresh22 as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(ia_vec as *mut ::core::ffi::c_void);
    CGlobals::OLP_t = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_7788: {
        k = 0 as ::core::ffi::c_int;
        while k < 4 as ::core::ffi::c_int {
            'port_c_scope_8804: {
                let fresh23 = &raw mut *CGlobals::OLP_t.offset(k as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8806: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::atomnum_t {
                        'port_c_scope_8810: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_8994: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_8995: {
                                    Gc_AN = Mc_AN;
                                    Cwan = *CGlobals::WhatSpecies_t.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO_t.offset(Cwan as isize);
                                }
                            }
                            let fresh24 = &raw mut *(*CGlobals::OLP_t.offset(k as isize))
                                .offset(Mc_AN as isize);
                            *fresh24 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN_t.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8813: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN_t.offset(Gc_AN as isize) {
                                    'port_c_scope_8817: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_8915: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_8916: {
                                                Gh_AN = *(*CGlobals::natn_t.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies_t.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO_t.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh25 = &raw mut *(*(*CGlobals::OLP_t
                                            .offset(k as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh25 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_8820: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_8824: {
                                                    let fresh26 =
                                                        &raw mut *(*(*(*CGlobals::OLP_t
                                                            .offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh26 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    fread(
                                                        *(*(*(*CGlobals::OLP_t.offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        )
                                                            as size_t,
                                                        tno1 as size_t,
                                                        fp,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::H_t = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch_t + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_7790: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch_t {
            'port_c_scope_8527: {
                let fresh27 = &raw mut *CGlobals::H_t.offset(k as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_8529: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::atomnum_t {
                        'port_c_scope_8533: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_8717: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_8718: {
                                    Gc_AN = Mc_AN;
                                    Cwan = *CGlobals::WhatSpecies_t.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO_t.offset(Cwan as isize);
                                }
                            }
                            let fresh28 = &raw mut *(*CGlobals::H_t.offset(k as isize))
                                .offset(Mc_AN as isize);
                            *fresh28 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN_t.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_8536: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN_t.offset(Gc_AN as isize) {
                                    'port_c_scope_8540: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_8638: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_8639: {
                                                Gh_AN = *(*CGlobals::natn_t.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies_t.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO_t.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh29 = &raw mut *(*(*CGlobals::H_t
                                            .offset(k as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh29 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_8543: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_8547: {
                                                    let fresh30 = &raw mut *(*(*(*CGlobals::H_t
                                                        .offset(k as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh30 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    fread(
                                                        *(*(*(*CGlobals::H_t.offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        )
                                                            as size_t,
                                                        tno1 as size_t,
                                                        fp,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if CGlobals::SpinP_switch_t == 3 as ::core::ffi::c_int {
        'port_c_scope_8243: {
            CGlobals::iHNL_t = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8245: {
                k = 0 as ::core::ffi::c_int;
                while k <= 2 as ::core::ffi::c_int {
                    'port_c_scope_8249: {
                        let fresh31 = &raw mut *CGlobals::iHNL_t.offset(k as isize);
                        *fresh31 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_8251: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::atomnum_t {
                                'port_c_scope_8255: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_8439: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_8440: {
                                            Gc_AN = Mc_AN;
                                            Cwan = *CGlobals::WhatSpecies_t.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO_t.offset(Cwan as isize);
                                        }
                                    }
                                    let fresh32 = &raw mut *(*CGlobals::iHNL_t.offset(k as isize))
                                        .offset(Mc_AN as isize);
                                    *fresh32 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN_t.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_8258: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN_t.offset(Gc_AN as isize) {
                                            'port_c_scope_8262: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_8360: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_8361: {
                                                        Gh_AN = *(*CGlobals::natn_t
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies_t
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO_t
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                let fresh33 = &raw mut *(*(*CGlobals::iHNL_t
                                                    .offset(k as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh33 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno0 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_8265: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_8269: {
                                                            let fresh34 =
                                                                &raw mut *(*(*(*CGlobals::iHNL_t
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize);
                                                            *fresh34 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno1 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                            fread(
                                                                *(*(*(*CGlobals::iHNL_t
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t,
                                                                tno1 as size_t,
                                                                fp,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                Mc_AN += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
    }
    CGlobals::DM_t = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(1 as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_7793: {
        m = 0 as ::core::ffi::c_int;
        while m < 1 as ::core::ffi::c_int {
            'port_c_scope_7896: {
                let fresh35 = &raw mut *CGlobals::DM_t.offset(m as isize);
                *fresh35 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::SpinP_switch_t + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_7898: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= CGlobals::SpinP_switch_t {
                        'port_c_scope_7902: {
                            let fresh36 =
                                &raw mut *(*CGlobals::DM_t.offset(m as isize)).offset(k as isize);
                            *fresh36 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum_t + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            *CGlobals::FNAN_t.offset(0 as ::core::ffi::c_int as isize) =
                                0 as ::core::ffi::c_int;
                            'port_c_scope_7905: {
                                Mc_AN = 1 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::atomnum_t {
                                    'port_c_scope_7909: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_8124: {
                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_8125: {
                                                Gc_AN = Mc_AN;
                                                Cwan =
                                                    *CGlobals::WhatSpecies_t.offset(Gc_AN as isize);
                                                tno0 =
                                                    *CGlobals::Spe_Total_NO_t.offset(Cwan as isize);
                                            }
                                        }
                                        let fresh37 = &raw mut *(*(*CGlobals::DM_t
                                            .offset(m as isize))
                                        .offset(k as isize))
                                        .offset(Mc_AN as isize);
                                        *fresh37 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (*CGlobals::FNAN_t.offset(Gc_AN as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_7912: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN_t.offset(Gc_AN as isize) {
                                                'port_c_scope_7916: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_8034: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_8035: {
                                                            Gh_AN = *(*CGlobals::natn_t
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies_t
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_NO_t
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    let fresh38 = &raw mut *(*(*(*CGlobals::DM_t
                                                        .offset(m as isize))
                                                    .offset(k as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh38 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno0 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_7919: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_7923: {
                                                                let fresh39 =
                                                                    &raw mut *(*(*(*(*CGlobals::DM_t
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh39 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            tno1 as size_t,
                                                                        ),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                fread(
                                                                    *(*(*(*(*CGlobals::DM_t
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                    ::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t,
                                                                    tno1 as size_t,
                                                                    fp,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    Mc_AN += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
            m += 1;
        }
    }
    N = CGlobals::Ngrid1_t * CGlobals::Ngrid2_t * CGlobals::Ngrid3_t;
    CGlobals::dDen_Grid_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    fread(
        CGlobals::dDen_Grid_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        N as size_t,
        fp,
    );
    CGlobals::dVHart_Grid_t = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(N as size_t),
    ) as *mut ::core::ffi::c_double;
    fread(
        CGlobals::dVHart_Grid_t as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        N as size_t,
        fp,
    );
    fclose(fp);
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_RestartFile(
    mut comm1: MPI_Comm,
    mut mode: *mut ::core::ffi::c_char,
    mut position: *mut ::core::ffi::c_char,
    mut filepath: *mut ::core::ffi::c_char,
    mut filename: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut side: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fileHKS: [::core::ffi::c_char; 500] = [0; 500];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_10563: {
            printf(
                b"<TRAN_RestartFile called, mode=%s pos=%s>\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                mode,
                position,
            );
            fflush(CGlobals::stdout);
        }
    }
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10518: {
            side = 0 as ::core::ffi::c_int;
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10521: {
            side = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_10522: {
            printf(
                b"mode=%s position=%s, not supported\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                mode,
                position,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    if strcasecmp(
        position,
        b"left\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10456: {
            sprintf(
                &raw mut fileHKS as *mut ::core::ffi::c_char,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
        }
    } else if strcasecmp(
        position,
        b"right\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10459: {
            sprintf(
                &raw mut fileHKS as *mut ::core::ffi::c_char,
                b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                filepath,
                filename,
            );
        }
    } else {
        'port_c_scope_10460: {
            printf(
                b"***ERROR***\n\nmode=%s position=%s, not supported\n\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                mode,
                position,
            );
            return 1 as ::core::ffi::c_int;
        }
    }
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_9986: {
            TRAN_Output_HKS(&raw mut fileHKS as *mut ::core::ffi::c_char);
        }
    } else if strcasecmp(mode, b"read\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_9989: {
            TRAN_Input_HKS(comm1, &raw mut fileHKS as *mut ::core::ffi::c_char);
            CGlobals::ScaleSize_e[side as usize] = CGlobals::ScaleSize_t;
            CGlobals::SpinP_switch_e[side as usize] = CGlobals::SpinP_switch_t;
            CGlobals::atomnum_e[side as usize] = CGlobals::atomnum_t;
            CGlobals::SpeciesNum_e[side as usize] = CGlobals::SpeciesNum_t;
            CGlobals::Max_FSNAN_e[side as usize] = CGlobals::Max_FSNAN_t;
            CGlobals::TCpyCell_e[side as usize] = CGlobals::TCpyCell_t;
            CGlobals::Matomnum_e[side as usize] = CGlobals::Matomnum_t;
            CGlobals::MatomnumF_e[side as usize] = CGlobals::MatomnumF_t;
            CGlobals::MatomnumS_e[side as usize] = CGlobals::MatomnumS_t;
            CGlobals::WhatSpecies_e[side as usize] = CGlobals::WhatSpecies_t;
            CGlobals::Spe_Total_CNO_e[side as usize] = CGlobals::Spe_Total_CNO_t;
            CGlobals::Spe_Total_NO_e[side as usize] = CGlobals::Spe_Total_NO_t;
            CGlobals::FNAN_e[side as usize] = CGlobals::FNAN_t;
            CGlobals::natn_e[side as usize] = CGlobals::natn_t;
            CGlobals::ncn_e[side as usize] = CGlobals::ncn_t;
            CGlobals::atv_ijk_e[side as usize] = CGlobals::atv_ijk_t;
            CGlobals::OLP_e[side as usize] = CGlobals::OLP_t;
            CGlobals::H_e[side as usize] = CGlobals::H_t;
            CGlobals::DM_e[side as usize] = CGlobals::DM_t;
            CGlobals::dDen_Grid_e[side as usize] = CGlobals::dDen_Grid_t;
            CGlobals::dVHart_Grid_e[side as usize] = CGlobals::dVHart_Grid_t;
            CGlobals::iHNL_e[side as usize] = CGlobals::iHNL_t;
            CGlobals::Ngrid1_e[side as usize] = CGlobals::Ngrid1_t;
            CGlobals::Ngrid2_e[side as usize] = CGlobals::Ngrid2_t;
            CGlobals::Ngrid3_e[side as usize] = CGlobals::Ngrid3_t;
            CGlobals::Num_Cells0_e[side as usize] = CGlobals::Num_Cells0_t;
            'port_c_scope_10017: {
                j = 1 as ::core::ffi::c_int;
                while j <= 3 as ::core::ffi::c_int {
                    'port_c_scope_10130: {
                        'port_c_scope_10131: {
                            k = 1 as ::core::ffi::c_int;
                            while k <= 3 as ::core::ffi::c_int {
                                'port_c_scope_10135: {
                                    CGlobals::tv_e[side as usize][j as usize][k as usize] =
                                        CGlobals::tv_t[j as usize][k as usize];
                                }
                                k += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            'port_c_scope_10018: {
                j = 1 as ::core::ffi::c_int;
                while j <= 3 as ::core::ffi::c_int {
                    'port_c_scope_10077: {
                        'port_c_scope_10078: {
                            k = 1 as ::core::ffi::c_int;
                            while k <= 3 as ::core::ffi::c_int {
                                'port_c_scope_10082: {
                                    CGlobals::gtv_e[side as usize][j as usize][k as usize] =
                                        CGlobals::gtv_t[j as usize][k as usize];
                                }
                                k += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            'port_c_scope_10019: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_10046: {
                        CGlobals::Grid_Origin_e[side as usize][i as usize] =
                            CGlobals::Grid_Origin_t[i as usize];
                    }
                    i += 1;
                }
            }
            CGlobals::Gxyz_e[side as usize] = CGlobals::Gxyz_t;
            CGlobals::ChemP_e[side as usize] = CGlobals::ChemP_t;
        }
    }
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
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
        pub(super) static mut SpeciesNum_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut Ngrid2_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut TRAN_dos_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_dos_Kspace_grid2: ::core::ffi::c_int;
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
    pub(super) static mut MatomnumF_t: ::core::ffi::c_int = 0;
    pub(super) static mut MatomnumS_t: ::core::ffi::c_int = 0;
    pub(super) static mut Matomnum_t: ::core::ffi::c_int = 0;
    pub(super) static mut atomnum_t: ::core::ffi::c_int = 0;
    pub(super) static mut SpinP_switch_t: ::core::ffi::c_int = 0;
    pub(super) static mut Max_FSNAN_t: ::core::ffi::c_int = 0;
    pub(super) static mut SpeciesNum_t: ::core::ffi::c_int = 0;
    pub(super) static mut iHNL_t: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut WhatSpecies_t: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut Spe_Total_CNO_t: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut Spe_Total_NO_t: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut FNAN_t: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut natn_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut ncn_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut atv_ijk_t: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut Grid_Origin_t: [::core::ffi::c_double; 4] = [0.; 4];
    pub(super) static mut Gxyz_t: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut OLP_t: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut H_t: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut DM_t: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut dDen_Grid_t: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut dVHart_Grid_t: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut Ngrid2_t: ::core::ffi::c_int = 0;
    pub(super) static mut Ngrid3_t: ::core::ffi::c_int = 0;
    pub(super) static mut Ngrid1_t: ::core::ffi::c_int = 0;
    pub(super) static mut Num_Cells0_t: ::core::ffi::c_int = 0;
    pub(super) static mut tv_t: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut gtv_t: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut ScaleSize_t: ::core::ffi::c_double = 0.;
    pub(super) static mut TCpyCell_t: ::core::ffi::c_int = 0;
    pub(super) static mut ChemP_t: ::core::ffi::c_double = 0.;
}

#[repr(C)]
pub struct _IO_wide_data {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: [u8; 0],
}
#[repr(C)]
pub struct _IO_marker {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
