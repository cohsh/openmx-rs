// Original source: source/Generating_MP_Special_Kpt.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn floor(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fmod(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub type EXX_t = EXX_Struct;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const debug1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const debug2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const debug3: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const debug4: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const debug5: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Generating_MP_Special_Kpt(
    mut atomnum: ::core::ffi::c_int,
    mut SpeciesNum: ::core::ffi::c_int,
    mut tv: *mut [::core::ffi::c_double; 4],
    mut Gxyz: *mut *mut ::core::ffi::c_double,
    mut InitN_USpin: *mut ::core::ffi::c_double,
    mut InitN_DSpin: *mut ::core::ffi::c_double,
    mut criterion_geo: ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut MG_SpeciesNum: ::core::ffi::c_int = 0;
    let mut MG_WhatSpecies: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut inversion_flag: ::core::ffi::c_int = 0;
    let mut Read_in_Lattice: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Read_in_Atom_Pos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut rlatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Read_in_Species: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut check_flag: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_44954: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"      Generation of Monkhorst-Pack k-points\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    Read_in_Atom_Pos = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11237: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_44912: {
                let fresh0 = &raw mut *Read_in_Atom_Pos.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Read_in_Lattice = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11239: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_44876: {
                let fresh1 = &raw mut *Read_in_Lattice.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    rlatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11241: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_44840: {
                let fresh2 = &raw mut *rlatt.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    inversion_flag = 0 as ::core::ffi::c_int
        * (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
            as ::core::ffi::c_int
        + (SpinP_switch == 3 as ::core::ffi::c_int) as ::core::ffi::c_int;
    'port_c_scope_11243: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_44758: {
                'port_c_scope_44759: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_44763: {
                            *(*Read_in_Lattice.offset(i as isize)).offset(j as isize) = (*tv
                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                [(j + 1 as ::core::ffi::c_int) as usize];
                            *(*rlatt.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::pi = PI;
    Cal_Reciprocal_Vectors(Read_in_Lattice, rlatt);
    'port_c_scope_11246: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_44665: {
                *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
            }
            i += 1;
        }
    }
    if debug1 == 1 as ::core::ffi::c_int {
        'port_c_scope_44604: {
            printf(b"Reciprocal lattice:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_44606: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_44610: {
                        printf(
                            b"K%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_44238: {
            MG_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            MG_SpeciesNum = SpeciesNum;
            Read_in_Species = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((MG_SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_44542: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_44546: {
                        *MG_WhatSpecies.offset(i as isize) = *WhatSpecies.offset(i as isize);
                    }
                    i += 1;
                }
            }
        }
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_44241: {
            MG_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            check_flag = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_44309: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum {
                    *check_flag.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            k = 0 as ::core::ffi::c_int;
            'port_c_scope_44311: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_44343: {
                        if *check_flag.offset(i as isize) == 0 as ::core::ffi::c_int {
                            'port_c_scope_44346: {
                                wan = *WhatSpecies.offset(i as isize);
                                *MG_WhatSpecies.offset(i as isize) = k;
                                *check_flag.offset(i as isize) = 1 as ::core::ffi::c_int;
                                'port_c_scope_44350: {
                                    j = i + 1 as ::core::ffi::c_int;
                                    while j <= atomnum {
                                        'port_c_scope_44357: {
                                            if *check_flag.offset(j as isize)
                                                == 0 as ::core::ffi::c_int
                                                && *WhatSpecies.offset(j as isize) == wan
                                                && criterion_geo
                                                    > fabs(
                                                        *InitN_USpin.offset(i as isize)
                                                            - *InitN_USpin.offset(j as isize),
                                                    )
                                                && criterion_geo
                                                    > fabs(
                                                        *InitN_DSpin.offset(i as isize)
                                                            - *InitN_DSpin.offset(j as isize),
                                                    )
                                            {
                                                'port_c_scope_44360: {
                                                    *MG_WhatSpecies.offset(j as isize) = k;
                                                    *check_flag.offset(j as isize) =
                                                        1 as ::core::ffi::c_int;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                k += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            MG_SpeciesNum = k;
            Read_in_Species = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((MG_SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            free(check_flag as *mut ::core::ffi::c_void);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_44244: {
            MG_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            MG_SpeciesNum = atomnum;
            Read_in_Species = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((MG_SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_44248: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum {
                    'port_c_scope_44252: {
                        *MG_WhatSpecies.offset(i as isize) = i - 1 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
        }
    }
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_11250: {
        i = 0 as ::core::ffi::c_int;
        while i < MG_SpeciesNum {
            'port_c_scope_43985: {
                'port_c_scope_43986: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= atomnum {
                        'port_c_scope_43999: {
                            wan = *MG_WhatSpecies.offset(j as isize);
                            if wan == i {
                                'port_c_scope_44003: {
                                    *(*Read_in_Atom_Pos.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) = *(*Gxyz
                                        .offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                    *(*Read_in_Atom_Pos.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) = *(*Gxyz
                                        .offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                    *(*Read_in_Atom_Pos.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) = *(*Gxyz
                                        .offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                        + *(*Gxyz.offset(j as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                *Read_in_Species.offset(i as isize) = k;
            }
            i += 1;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_43889: {
            'port_c_scope_43890: {
                i = 0 as ::core::ffi::c_int;
                while i < MG_SpeciesNum {
                    'port_c_scope_43894: {
                        if i == 0 as ::core::ffi::c_int {
                            'port_c_scope_43952: {
                                k = 0 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_43953: {
                                k = *Read_in_Species.offset((i - 1 as ::core::ffi::c_int) as isize);
                            }
                        }
                        'port_c_scope_43896: {
                            j = k;
                            while j < *Read_in_Species.offset(i as isize) {
                                'port_c_scope_43900: {
                                    printf(
                                        b"Species %2d  (%10.5f,%10.5f,%10.5f)\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i,
                                        *(*Read_in_Atom_Pos.offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*Read_in_Atom_Pos.offset(j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*Read_in_Atom_Pos.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                    );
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
    CGlobals::smallvalue = criterion_geo;
    MP_Special_Kpt(
        atomnum,
        MG_SpeciesNum,
        Read_in_Lattice,
        Read_in_Atom_Pos,
        inversion_flag,
        knum_i,
        knum_j,
        knum_k,
        Read_in_Species,
    );
    free(Read_in_Species as *mut ::core::ffi::c_void);
    free(MG_WhatSpecies as *mut ::core::ffi::c_void);
    'port_c_scope_11256: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_11332: {
                free(*Read_in_Atom_Pos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Read_in_Atom_Pos as *mut ::core::ffi::c_void);
    'port_c_scope_11258: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_11303: {
                free(*rlatt.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rlatt as *mut ::core::ffi::c_void);
    'port_c_scope_11260: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_11273: {
                free(*Read_in_Lattice.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Read_in_Lattice as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn MP_Special_Kpt(
    mut atom_num: ::core::ffi::c_int,
    mut atom_type: ::core::ffi::c_int,
    mut Read_in_Lattice: *mut *mut ::core::ffi::c_double,
    mut Read_in_Atom_Pos: *mut *mut ::core::ffi::c_double,
    mut inversion_flag: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut Read_in_Species: *mut ::core::ffi::c_int,
) {
    let mut sym_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut rsym_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut Gsym_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut pureGsym: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut ksym_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut op_num: ::core::ffi::c_int = 0;
    let mut op_num_max: ::core::ffi::c_int = 0;
    let mut op_num_original: ::core::ffi::c_int = 0;
    let mut ksym_num: ::core::ffi::c_int = 0;
    let mut pureG_num: ::core::ffi::c_int = 0;
    let mut num_pure_pnt_op: ::core::ffi::c_int = 0;
    let mut trans_op_vec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut inversion_sym: ::core::ffi::c_int = 0;
    let mut inv: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut tmpsym: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut tmpisym: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut vasp_symop: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut vasp_opnum: ::core::ffi::c_int = 0;
    let mut vasp_transopvec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut vasp_numpurepntop: ::core::ffi::c_int = 0;
    let mut opok: ::core::ffi::c_int = 0;
    let mut transok: ::core::ffi::c_int = 0;
    let mut kopen: ::core::ffi::c_int = 0;
    let mut iopen: ::core::ffi::c_int = 0;
    let mut jopen: ::core::ffi::c_int = 0;
    let mut kpt_num: ::core::ffi::c_int = 0;
    let mut tmpWeight: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut shift_keep: ::core::ffi::c_int = 0;
    let mut tmpK1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmpK2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmpK3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ktmp: [::core::ffi::c_double; 3] = [0.; 3];
    let mut kx: ::core::ffi::c_double = 0.;
    let mut ky: ::core::ffi::c_double = 0.;
    let mut kz: ::core::ffi::c_double = 0.;
    let mut shift: [::core::ffi::c_double; 3] = [0.; 3];
    let mut tmp_shift: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rlatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut platt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut lattice_vector: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut klatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut bravais_type: ::core::ffi::c_int = 0;
    let mut pcell_brav: ::core::ffi::c_int = 0;
    let mut npcell: ::core::ffi::c_int = 0;
    let mut pcell_parameters: [::core::ffi::c_double; 6] = [0.; 6];
    let mut cell_parameters: [::core::ffi::c_double; 6] = [0.; 6];
    let mut cell_vol: ::core::ffi::c_double = 0.;
    let mut ptran_vec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut con_cell: [::core::ffi::c_double; 6] = [0.; 6];
    let mut cos1: ::core::ffi::c_double = 0.;
    let mut cos2: ::core::ffi::c_double = 0.;
    let mut cos3: ::core::ffi::c_double = 0.;
    let mut atomic_position: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut atom_species: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut s: ::core::ffi::c_int = 0;
    let mut whetherNonEquiv: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    CGlobals::pi = PI;
    lattice_vector = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    rlatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    platt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    klatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11443: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_43744: {
                let fresh3 = &raw mut *lattice_vector.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh4 = &raw mut *platt.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh5 = &raw mut *rlatt.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh6 = &raw mut *klatt.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    op_num_max = 48 as ::core::ffi::c_int;
    sym_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(op_num_max as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11446: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_43645: {
                let fresh7 = &raw mut *sym_op.offset(k as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_43647: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_43651: {
                            let fresh8 = &raw mut *(*sym_op.offset(k as isize)).offset(i as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_43653: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    *(*(*sym_op.offset(k as isize)).offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    pureGsym = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(op_num_max as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11448: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_43549: {
                let fresh9 = &raw mut *pureGsym.offset(k as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_43551: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_43555: {
                            let fresh10 =
                                &raw mut *(*pureGsym.offset(k as isize)).offset(i as isize);
                            *fresh10 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_43557: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    *(*(*pureGsym.offset(k as isize)).offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    trans_op_vec = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(op_num_max as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11450: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_43488: {
                let fresh11 = &raw mut *trans_op_vec.offset(k as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_43490: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        *(*trans_op_vec.offset(k as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if atom_num < atom_type {
        'port_c_scope_43472: {
            printf(
                b"Error!\nAtomic number should not be smaller than atomic species number.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    atomic_position = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((atom_num + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11453: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num + 2 as ::core::ffi::c_int {
            'port_c_scope_43407: {
                let fresh12 = &raw mut *atomic_position.offset(k as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_43409: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        *(*atomic_position.offset(k as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    ptran_vec = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((atom_num + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11455: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num + 2 as ::core::ffi::c_int {
            'port_c_scope_43340: {
                let fresh13 = &raw mut *ptran_vec.offset(k as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_43342: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        *(*ptran_vec.offset(k as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    atom_species = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(atom_type as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11457: {
        i = 0 as ::core::ffi::c_int;
        while i < atom_type {
            *atom_species.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    'port_c_scope_11458: {
        i = 0 as ::core::ffi::c_int;
        while i < atom_num {
            'port_c_scope_43265: {
                'port_c_scope_43266: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_43270: {
                            *(*atomic_position.offset(i as isize)).offset(j as isize) =
                                *(*Read_in_Atom_Pos.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11459: {
        i = 0 as ::core::ffi::c_int;
        while i < atom_type {
            'port_c_scope_43240: {
                *atom_species.offset(i as isize) = *Read_in_Species.offset(i as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_11461: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_41484: {
                'port_c_scope_41485: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_41489: {
                            *(*lattice_vector.offset(i as isize)).offset(j as isize) =
                                *(*Read_in_Lattice.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_11462: {
        i = 0 as ::core::ffi::c_int;
        while i < 6 as ::core::ffi::c_int {
            'port_c_scope_41457: {
                cell_parameters[i as usize] = 0.0f64;
                pcell_parameters[i as usize] = 0.0f64;
            }
            i += 1;
        }
    }
    bravais_type = Finding_Bravais_Lattice_Type(
        lattice_vector,
        &raw mut cell_parameters as *mut ::core::ffi::c_double,
    );
    if myid == Host_ID {
        'port_c_scope_41043: {
            match bravais_type {
                1 => {
                    printf(
                        b"  Found a simple cubic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                2 => {
                    printf(
                        b"  Found a body-centered cubic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                3 => {
                    printf(
                        b"  Found a face-centered cubic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                4 => {
                    printf(
                        b"  Found a primitive hexagonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                5 => {
                    printf(
                        b"  Found a primitive tetragonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                6 => {
                    printf(
                        b"  Found a body-centered tetragonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                7 => {
                    printf(
                        b"  Found a rhombohedral lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                8 => {
                    printf(
                        b"  Found a primitive orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                9 => {
                    printf(
                        b"  Found a body-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                10 => {
                    printf(
                        b"  Found a face-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                11 => {
                    printf(
                        b"  Found a base-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                12 => {
                    printf(
                        b"  Found a primitive monoclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                13 => {
                    printf(
                        b"  Found a base-centered monoclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                14 => {
                    printf(
                        b"  Found a primitive triclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                _ => {}
            }
            printf(b"  Lattice parameters are:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_41046: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_41112: {
                        if cell_parameters[i as usize] != 0.0f64 {
                            'port_c_scope_41115: {
                                if i == 0 as ::core::ffi::c_int {
                                    'port_c_scope_41118: {
                                        printf(
                                            b"  a=%10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            cell_parameters[i as usize],
                                        );
                                    }
                                } else if i == 1 as ::core::ffi::c_int {
                                    'port_c_scope_41121: {
                                        printf(
                                            b"  b/a=%10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            cell_parameters[i as usize],
                                        );
                                    }
                                } else if i == 2 as ::core::ffi::c_int {
                                    'port_c_scope_41124: {
                                        printf(
                                            b"  c/a=%10.5f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            cell_parameters[i as usize],
                                        );
                                    }
                                } else {
                                    'port_c_scope_41125: {
                                        if fabs(cos(cell_parameters[i as usize]))
                                            > CGlobals::smallvalue
                                        {
                                            'port_c_scope_41128: {
                                                if i == 3 as ::core::ffi::c_int {
                                                    'port_c_scope_41131: {
                                                        printf(
                                                            b"  Alpha is %10.5f and cos(Alpha) is %10.5f.\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            cell_parameters[i as usize] / CGlobals::pi * 180.0f64,
                                                            cos(cell_parameters[i as usize]),
                                                        );
                                                    }
                                                } else if i == 4 as ::core::ffi::c_int {
                                                    'port_c_scope_41134: {
                                                        printf(
                                                            b"  Beta is %10.5f and cos(Beta) is %10.5f.\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            cell_parameters[i as usize] / CGlobals::pi * 180.0f64,
                                                            cos(cell_parameters[i as usize]),
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_41135: {
                                                        printf(
                                                            b"  Gamma is %10.5f and cos(Gamma) is %10.5f.\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            cell_parameters[i as usize] / CGlobals::pi * 180.0f64,
                                                            cos(cell_parameters[i as usize]),
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    i += 1;
                }
            }
            printf(b"  Lattice vectors are:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_41048: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_41063: {
                        printf(
                            b"  (%5.2f, %5.2f, %5.2f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*lattice_vector.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*lattice_vector.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*lattice_vector.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            printf(
                b"  The volume of unit cell is %10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Cal_Cell_Volume(lattice_vector),
            );
        }
    }
    pcell_brav = Chk_Primitive_Cell(
        bravais_type,
        &raw mut cell_parameters as *mut ::core::ffi::c_double,
        Read_in_Lattice,
        atomic_position,
        atom_species,
        atom_num,
        atom_type,
        platt,
        ptran_vec,
        &raw mut pcell_parameters as *mut ::core::ffi::c_double,
        &raw mut npcell,
    );
    if myid == Host_ID {
        'port_c_scope_38058: {
            printf(
                b"  In Chk_Primitive_Cell,\n  the found primitive cell is \0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            match pcell_brav {
                1 => {
                    printf(
                        b"  a simple cubic lattice.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                2 => {
                    printf(
                        b"  a body-centered cubic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                3 => {
                    printf(
                        b"  a face-centered cubic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                4 => {
                    printf(
                        b"  a primitive hexagonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                5 => {
                    printf(
                        b"  a primitive tetragonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                6 => {
                    printf(
                        b"  a body-centered tetragonal lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                7 => {
                    printf(
                        b"  a rhombohedral lattice.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
                8 => {
                    printf(
                        b"  a primitive orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                9 => {
                    printf(
                        b"  a body-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                10 => {
                    printf(
                        b"  a face-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                11 => {
                    printf(
                        b"  a base-centered orthorhombic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                12 => {
                    printf(
                        b"  a primitive monoclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                13 => {
                    printf(
                        b"  a base-centered monoclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                14 => {
                    printf(
                        b"  a primitive triclinic lattice.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                _ => {}
            }
            printf(
                b"  Primitive lattice vectors are:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_38062: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_38076: {
                        printf(
                            b"  P%1d (%10.5f,%10.5f,%10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            printf(
                b"  There are %2d primitive cells contained in your original cell.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                npcell,
            );
        }
    }
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_37992: {
            printf(b"Transfer atomic coordinates.\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"Original:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_37995: {
                i = 0 as ::core::ffi::c_int;
                while i < atom_num {
                    'port_c_scope_37999: {
                        printf(
                            b"atom%2d %10.5f, %10.5f, %10.5f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*Read_in_Atom_Pos.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*Read_in_Atom_Pos.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*Read_in_Atom_Pos.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    Atomic_Coordinates_Transform(
        Read_in_Atom_Pos,
        atomic_position,
        atom_num,
        Read_in_Lattice,
        lattice_vector,
    );
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_37413: {
            printf(b"Transfered:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_37415: {
                i = 0 as ::core::ffi::c_int;
                while i < atom_num {
                    'port_c_scope_37419: {
                        printf(
                            b"atom%2d %10.5f, %10.5f, %10.5f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*atomic_position.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    op_num = Bravais_Lattice_Symmetry(bravais_type, sym_op);
    if debug1 == 1 as ::core::ffi::c_int {
        'port_c_scope_37293: {
            printf(
                b"In subroutine Bravais_Lattice_Symmetry:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"Totally found %4d symmtry operations\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                op_num,
            );
        }
    }
    if debug1 == 1 as ::core::ffi::c_int {
        'port_c_scope_37208: {
            'port_c_scope_37209: {
                k = 0 as ::core::ffi::c_int;
                while k < op_num {
                    'port_c_scope_37213: {
                        'port_c_scope_37214: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_37218: {
                                    'port_c_scope_37219: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < 3 as ::core::ffi::c_int {
                                            'port_c_scope_37223: {
                                                if *(*(*sym_op.offset(k as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize)
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_37226: {
                                                        printf(
                                                            b"    sym_op[%2d][%1d][%1d]=%2d.0 ;\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            k,
                                                            i,
                                                            j,
                                                            *(*(*sym_op.offset(k as isize))
                                                                .offset(i as isize))
                                                            .offset(j as isize),
                                                        );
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
                    k += 1;
                }
            }
        }
    }
    Get_Symmetry_Operation(
        sym_op,
        &raw mut op_num,
        atomic_position,
        atom_species,
        atom_num,
        atom_type,
        &raw mut num_pure_pnt_op,
        trans_op_vec,
    );
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_37178: {
            printf(
                b"In subroutine Get_Symmetry_Operation:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_37156: {
            printf(
                b"  Found allowed symmetry operation number is %2d.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                op_num,
            );
            printf(
                b"  Among them there are %2d pure point group operations.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                num_pure_pnt_op,
            );
        }
    }
    kpt_num = 0 as ::core::ffi::c_int;
    if myid == Host_ID {
        'port_c_scope_36221: {
            printf(
                b"  Sampling grids are %3dx%3dx%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                knum_i,
                knum_j,
                knum_k,
            );
        }
    }
    tmpK1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * knum_i * knum_j * knum_k) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmpK2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * knum_i * knum_j * knum_k) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmpK3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * knum_i * knum_j * knum_k) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmpWeight = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * knum_i * knum_j * knum_k) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11486: {
        i = 0 as ::core::ffi::c_int;
        while i < 8 as ::core::ffi::c_int * knum_i * knum_j * knum_k {
            'port_c_scope_36084: {
                *tmpK1.offset(i as isize) =
                    -(1234567 as ::core::ffi::c_int) as ::core::ffi::c_double;
                *tmpK2.offset(i as isize) =
                    -(1234567 as ::core::ffi::c_int) as ::core::ffi::c_double;
                *tmpK3.offset(i as isize) =
                    -(1234567 as ::core::ffi::c_int) as ::core::ffi::c_double;
                *tmpWeight.offset(i as isize) = 0 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    op_num_original = op_num;
    Gsym_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(op_num_original as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11489: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_original {
            'port_c_scope_35984: {
                let fresh17 = &raw mut *Gsym_op.offset(k as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_35986: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_35990: {
                            let fresh18 =
                                &raw mut *(*Gsym_op.offset(k as isize)).offset(i as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_35992: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    *(*(*Gsym_op.offset(k as isize)).offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    rsym_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(op_num_original as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11491: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_original {
            'port_c_scope_35888: {
                let fresh19 = &raw mut *rsym_op.offset(k as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_35890: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_35894: {
                            let fresh20 =
                                &raw mut *(*rsym_op.offset(k as isize)).offset(i as isize);
                            *fresh20 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_35896: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    *(*(*rsym_op.offset(k as isize)).offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_35827: {
            printf(b"Cryatal Lattice:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_35829: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_35833: {
                        printf(
                            b"A%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*Read_in_Lattice.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*Read_in_Lattice.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*Read_in_Lattice.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    Symmetry_Operation_Transform(sym_op, rsym_op, op_num, lattice_vector, Read_in_Lattice);
    Cal_Reciprocal_Vectors(Read_in_Lattice, rlatt);
    'port_c_scope_11495: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_35657: {
                *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*klatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                        / knum_i as ::core::ffi::c_double;
                *(*klatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        / knum_j as ::core::ffi::c_double;
                *(*klatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                        / knum_k as ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if debug1 == 1 as ::core::ffi::c_int {
        'port_c_scope_35595: {
            printf(b"Reciprocal lattice:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_35597: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_35601: {
                        printf(
                            b"K%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_35536: {
            printf(b"Basis of k-points:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_35538: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_35542: {
                        printf(
                            b"K%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*klatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*klatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*klatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_35377: {
            printf(b"before transfer rsym_op is:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_35379: {
                k = 0 as ::core::ffi::c_int;
                while k < op_num {
                    'port_c_scope_35383: {
                        printf(
                            b"openmx rsym_op %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            k + 1 as ::core::ffi::c_int,
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*rsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*rsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*rsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*rsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    k += 1;
                }
            }
        }
    }
    Symmetry_Operation_Transform(rsym_op, Gsym_op, op_num, Read_in_Lattice, rlatt);
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_35205: {
            printf(b"after transfer Gsym_op is:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_35207: {
                k = 0 as ::core::ffi::c_int;
                while k < op_num {
                    'port_c_scope_35211: {
                        printf(
                            b"openmx Gsym_op %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            k + 1 as ::core::ffi::c_int,
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*Gsym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    k += 1;
                }
            }
        }
    }
    'port_c_scope_11501: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_35127: {
                *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                        / knum_i as ::core::ffi::c_double;
                *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        / knum_j as ::core::ffi::c_double;
                *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                        / knum_k as ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    bravais_type = Finding_Bravais_Lattice_Type(
        rlatt,
        &raw mut cell_parameters as *mut ::core::ffi::c_double,
    );
    shift[0 as ::core::ffi::c_int as usize] = 0.0f64;
    shift[1 as ::core::ffi::c_int as usize] = 0.0f64;
    shift[2 as ::core::ffi::c_int as usize] = 0.0f64;
    shift[0 as ::core::ffi::c_int as usize] = shift[0 as ::core::ffi::c_int as usize]
        + 0.5f64
            * fmod(
                (knum_i + 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                2.0f64,
            );
    shift[1 as ::core::ffi::c_int as usize] = shift[1 as ::core::ffi::c_int as usize]
        + 0.5f64
            * fmod(
                (knum_j + 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                2.0f64,
            );
    shift[2 as ::core::ffi::c_int as usize] = shift[2 as ::core::ffi::c_int as usize]
        + 0.5f64
            * fmod(
                (knum_k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double,
                2.0f64,
            );
    Cal_Reciprocal_Vectors(rlatt, platt);
    'port_c_scope_11510: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_28080: {
                *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
                *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                        / 2.0f64
                        / CGlobals::pi;
            }
            i += 1;
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_27970: {
            printf(b"shift test\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_27972: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_28025: {
                        printf(
                            b"K%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*klatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*klatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*klatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_27973: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_27977: {
                        printf(
                            b"PINV%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    kx = shift[0 as ::core::ffi::c_int as usize]
        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
        + shift[1 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
        + shift[2 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize);
    ky = shift[0 as ::core::ffi::c_int as usize]
        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        + shift[1 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
        + shift[2 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize);
    kz = shift[0 as ::core::ffi::c_int as usize]
        * *(*klatt.offset(0 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize)
        + shift[1 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
        + shift[2 as ::core::ffi::c_int as usize]
            * *(*klatt.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize);
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_27816: {
            printf(
                b"T (%10.5f, %10.5f, %10.5f)\n\0" as *const u8 as *const ::core::ffi::c_char,
                kx,
                ky,
                kz,
            );
        }
    }
    tmp_shift[0 as ::core::ffi::c_int as usize] = kx
        * *(*platt.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
        + ky * *(*platt.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        + kz * *(*platt.offset(0 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    tmp_shift[1 as ::core::ffi::c_int as usize] = kx
        * *(*platt.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
        + ky * *(*platt.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        + kz * *(*platt.offset(1 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    tmp_shift[2 as ::core::ffi::c_int as usize] = kx
        * *(*platt.offset(2 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
        + ky * *(*platt.offset(2 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        + kz * *(*platt.offset(2 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_27670: {
            printf(
                b"tmp shift (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                tmp_shift[0 as ::core::ffi::c_int as usize],
                tmp_shift[1 as ::core::ffi::c_int as usize],
                tmp_shift[2 as ::core::ffi::c_int as usize],
            );
        }
    }
    tmp_shift[0 as ::core::ffi::c_int as usize] = fmod(
        tmp_shift[0 as ::core::ffi::c_int as usize] + 1000.25f64,
        1.0f64,
    ) - 0.25f64;
    tmp_shift[1 as ::core::ffi::c_int as usize] = fmod(
        tmp_shift[1 as ::core::ffi::c_int as usize] + 1000.25f64,
        1.0f64,
    ) - 0.25f64;
    tmp_shift[2 as ::core::ffi::c_int as usize] = fmod(
        tmp_shift[2 as ::core::ffi::c_int as usize] + 1000.25f64,
        1.0f64,
    ) - 0.25f64;
    kx = shift[0 as ::core::ffi::c_int as usize];
    ky = shift[1 as ::core::ffi::c_int as usize];
    kz = shift[2 as ::core::ffi::c_int as usize];
    shift[0 as ::core::ffi::c_int as usize] = tmp_shift[0 as ::core::ffi::c_int as usize];
    shift[1 as ::core::ffi::c_int as usize] = tmp_shift[1 as ::core::ffi::c_int as usize];
    shift[2 as ::core::ffi::c_int as usize] = tmp_shift[2 as ::core::ffi::c_int as usize];
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_27538: {
            printf(
                b"General checking shift is %10.5f, %10.5f, %10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                shift[0 as ::core::ffi::c_int as usize],
                shift[1 as ::core::ffi::c_int as usize],
                shift[2 as ::core::ffi::c_int as usize],
            );
        }
    }
    shift_keep = 1 as ::core::ffi::c_int;
    if fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
        && fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
        || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            && fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
        || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            && fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
    {
        'port_c_scope_27444: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    if (bravais_type == 1 as ::core::ffi::c_int
        || bravais_type == 3 as ::core::ffi::c_int
        || bravais_type == 6 as ::core::ffi::c_int
        || bravais_type == 7 as ::core::ffi::c_int
        || bravais_type == 10 as ::core::ffi::c_int)
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue)
    {
        'port_c_scope_27328: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    if bravais_type == 2 as ::core::ffi::c_int
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
    {
        'port_c_scope_27279: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    if bravais_type == 4 as ::core::ffi::c_int
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
    {
        'port_c_scope_27230: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    if (bravais_type == 5 as ::core::ffi::c_int
        || bravais_type == 11 as ::core::ffi::c_int
        || bravais_type == 13 as ::core::ffi::c_int)
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue)
    {
        'port_c_scope_27038: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    if bravais_type == 9 as ::core::ffi::c_int
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue)
        && (fabs(shift[0 as ::core::ffi::c_int as usize]) > CGlobals::smallvalue
            || fabs(shift[1 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue
            || fabs(shift[2 as ::core::ffi::c_int as usize] - 0.5f64) > CGlobals::smallvalue)
    {
        'port_c_scope_26857: {
            shift_keep = 0 as ::core::ffi::c_int;
        }
    }
    shift[0 as ::core::ffi::c_int as usize] = kx;
    shift[1 as ::core::ffi::c_int as usize] = ky;
    shift[2 as ::core::ffi::c_int as usize] = kz;
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_26821: {
            printf(
                b"shift_keep=%1d\n\0" as *const u8 as *const ::core::ffi::c_char,
                shift_keep,
            );
        }
    }
    if shift_keep == 0 as ::core::ffi::c_int {
        'port_c_scope_15055: {
            'port_c_scope_15139: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_26797: {
                        *(*atomic_position.offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            *atom_species.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            pureG_num = Bravais_Lattice_Symmetry(bravais_type, sym_op);
            Get_Symmetry_Operation(
                sym_op,
                &raw mut pureG_num,
                atomic_position,
                atom_species,
                1 as ::core::ffi::c_int,
                1 as ::core::ffi::c_int,
                &raw mut num_pure_pnt_op,
                trans_op_vec,
            );
            Cal_Reciprocal_Vectors(Read_in_Lattice, platt);
            'port_c_scope_15144: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_16448: {
                        *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            *(*platt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                                / 2.0f64
                                / CGlobals::pi;
                        *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                            *(*platt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                                / 2.0f64
                                / CGlobals::pi;
                        *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                            *(*platt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                                / 2.0f64
                                / CGlobals::pi;
                    }
                    i += 1;
                }
            }
            if debug4 == 1 as ::core::ffi::c_int {
                'port_c_scope_16392: {
                    'port_c_scope_16393: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_16397: {
                                printf(
                                    b"K%1d (%10.5f, %10.5f, %10.5f)\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i + 1 as ::core::ffi::c_int,
                                    *(*platt.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*platt.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*platt.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                }
            }
            Symmetry_Operation_Transform(sym_op, pureGsym, pureG_num, rlatt, platt);
            if debug4 == 1 as ::core::ffi::c_int {
                'port_c_scope_15149: {
                    'port_c_scope_15150: {
                        k = 0 as ::core::ffi::c_int;
                        while k < pureG_num {
                            'port_c_scope_15154: {
                                printf(
                                    b"pureGsym %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    k + 1 as ::core::ffi::c_int,
                                );
                                printf(
                                    b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                );
                                printf(
                                    b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                );
                                printf(
                                    b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                    *(*(*pureGsym.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            k += 1;
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_15056: {
            pureG_num = 1 as ::core::ffi::c_int;
            'port_c_scope_15058: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_15101: {
                        'port_c_scope_15102: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_15106: {
                                    *(*(*pureGsym.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize))
                                    .offset(j as isize) = 0 as ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            *(*(*pureGsym.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *(*(*pureGsym.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *(*(*pureGsym.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
        }
    }
    inversion_sym = 0 as ::core::ffi::c_int;
    'port_c_scope_11543: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            if *(*(*Gsym_op.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                == -(1 as ::core::ffi::c_int)
                && *(*(*Gsym_op.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    == -(1 as ::core::ffi::c_int)
                && *(*(*Gsym_op.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    == 0 as ::core::ffi::c_int
                && *(*(*Gsym_op.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    == -(1 as ::core::ffi::c_int)
            {
                inversion_sym = 1 as ::core::ffi::c_int;
                break;
            } else {
                k += 1;
            }
        }
    }
    if inversion_sym == 0 as ::core::ffi::c_int && inversion_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_14173: {
            if debug4 == 1 as ::core::ffi::c_int {
                'port_c_scope_14877: {
                    printf(
                        b"Collinear case and inversion symmetry does not exist.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            ksym_num = 2 as ::core::ffi::c_int * op_num;
            ksym_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(ksym_num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_14280: {
                k = 0 as ::core::ffi::c_int;
                while k < ksym_num {
                    'port_c_scope_14804: {
                        let fresh21 = &raw mut *ksym_op.offset(k as isize);
                        *fresh21 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_14806: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_14810: {
                                    let fresh22 =
                                        &raw mut *(*ksym_op.offset(k as isize)).offset(i as isize);
                                    *fresh22 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            inv = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            tmpsym = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            tmpisym = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_14284: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_14718: {
                        let fresh23 = &raw mut *inv.offset(i as isize);
                        *fresh23 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        let fresh24 = &raw mut *tmpsym.offset(i as isize);
                        *fresh24 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        let fresh25 = &raw mut *tmpisym.offset(i as isize);
                        *fresh25 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            *(*inv.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
            *(*inv.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
            *(*inv.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *(*inv.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
            'port_c_scope_14294: {
                k = 0 as ::core::ffi::c_int;
                while k < op_num {
                    'port_c_scope_14367: {
                        Matrix_Copy32(tmpsym, 3 as ::core::ffi::c_int, Gsym_op, k);
                        Matrix_Productor(3 as ::core::ffi::c_int, inv, tmpsym, tmpisym);
                        Matrix_Copy23(tmpisym, 3 as ::core::ffi::c_int, ksym_op, k + op_num);
                    }
                    k += 1;
                }
            }
            'port_c_scope_14295: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_14323: {
                        free(*inv.offset(i as isize) as *mut ::core::ffi::c_void);
                        free(*tmpsym.offset(i as isize) as *mut ::core::ffi::c_void);
                        free(*tmpisym.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(inv as *mut ::core::ffi::c_void);
            free(tmpsym as *mut ::core::ffi::c_void);
            free(tmpisym as *mut ::core::ffi::c_void);
        }
    } else {
        'port_c_scope_14174: {
            if debug4 == 1 as ::core::ffi::c_int {
                'port_c_scope_14253: {
                    if inversion_sym == 1 as ::core::ffi::c_int {
                        'port_c_scope_14256: {
                            printf(
                                b"Inversion does EXIST.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    } else {
                        'port_c_scope_14257: {
                            printf(
                                b"Noncollinear calculation.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
            ksym_num = op_num;
            ksym_op = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(ksym_num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_14178: {
                k = 0 as ::core::ffi::c_int;
                while k < ksym_num {
                    'port_c_scope_14182: {
                        let fresh26 = &raw mut *ksym_op.offset(k as isize);
                        *fresh26 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_14184: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_14188: {
                                    let fresh27 =
                                        &raw mut *(*ksym_op.offset(k as isize)).offset(i as isize);
                                    *fresh27 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                i += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
    }
    'port_c_scope_11545: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            'port_c_scope_14108: {
                'port_c_scope_14109: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_14113: {
                            'port_c_scope_14114: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_14118: {
                                        *(*(*ksym_op.offset(k as isize)).offset(i as isize))
                                            .offset(j as isize) = *(*(*Gsym_op.offset(k as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_13952: {
            'port_c_scope_13953: {
                k = 0 as ::core::ffi::c_int;
                while k < ksym_num {
                    'port_c_scope_13957: {
                        printf(
                            b"openmx ksym_op %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            k + 1 as ::core::ffi::c_int,
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*ksym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*ksym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"%2d %2d %2d \n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*(*ksym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*ksym_op.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    k += 1;
                }
            }
        }
    }
    kpt_num = Generate_MP_Special_Kpt(
        knum_i,
        knum_j,
        knum_k,
        ksym_op,
        ksym_num,
        pureGsym,
        pureG_num,
        &raw mut shift as *mut ::core::ffi::c_double,
        tmpK1,
        tmpK2,
        tmpK3,
        tmpWeight,
    );
    CGlobals::num_non_eq_kpt = kpt_num;
    CGlobals::NE_KGrids1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(kpt_num as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::NE_KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(kpt_num as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::NE_KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(kpt_num as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::NE_T_k_op = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(kpt_num as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::alloc_first[23 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    'port_c_scope_11554: {
        k = 0 as ::core::ffi::c_int;
        while k < kpt_num {
            'port_c_scope_12426: {
                *CGlobals::NE_KGrids1.offset(k as isize) = *tmpK1.offset(k as isize);
                *CGlobals::NE_KGrids2.offset(k as isize) = *tmpK2.offset(k as isize);
                *CGlobals::NE_KGrids3.offset(k as isize) = *tmpK3.offset(k as isize);
                *CGlobals::NE_T_k_op.offset(k as isize) = *tmpWeight.offset(k as isize);
                *tmpK1.offset(k as isize) = 0.0f64;
                *tmpK2.offset(k as isize) = 0.0f64;
                *tmpK3.offset(k as isize) = 0.0f64;
                *tmpWeight.offset(k as isize) = 0 as ::core::ffi::c_int;
            }
            k += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_12088: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  Number of non-equivalent k points is %2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                kpt_num,
            );
            printf(
                b"  Generated Monkhorst-Pack k-points with a weight\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_12092: {
                k = 0 as ::core::ffi::c_int;
                while k < kpt_num {
                    'port_c_scope_12096: {
                        printf(
                            b"%20.14f%20.14f%20.14f%14d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *CGlobals::NE_KGrids1.offset(k as isize),
                            *CGlobals::NE_KGrids2.offset(k as isize),
                            *CGlobals::NE_KGrids3.offset(k as isize),
                            *CGlobals::NE_T_k_op.offset(k as isize),
                        );
                    }
                    k += 1;
                }
            }
        }
    }
    free(tmpK1 as *mut ::core::ffi::c_void);
    free(tmpK2 as *mut ::core::ffi::c_void);
    free(tmpK3 as *mut ::core::ffi::c_void);
    free(tmpWeight as *mut ::core::ffi::c_void);
    'port_c_scope_11561: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_12007: {
                free(*lattice_vector.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*platt.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rlatt.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*klatt.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(lattice_vector as *mut ::core::ffi::c_void);
    free(platt as *mut ::core::ffi::c_void);
    free(rlatt as *mut ::core::ffi::c_void);
    free(klatt as *mut ::core::ffi::c_void);
    'port_c_scope_11566: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_original {
            'port_c_scope_11929: {
                'port_c_scope_11930: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_11945: {
                            free(*(*Gsym_op.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Gsym_op.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(Gsym_op as *mut ::core::ffi::c_void);
    'port_c_scope_11568: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_original {
            'port_c_scope_11871: {
                'port_c_scope_11872: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_11887: {
                            free(*(*rsym_op.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*rsym_op.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(rsym_op as *mut ::core::ffi::c_void);
    'port_c_scope_11570: {
        k = 0 as ::core::ffi::c_int;
        while k < ksym_num {
            'port_c_scope_11813: {
                'port_c_scope_11814: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_11829: {
                            free(*(*ksym_op.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*ksym_op.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(ksym_op as *mut ::core::ffi::c_void);
    'port_c_scope_11572: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_11756: {
                'port_c_scope_11757: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_11772: {
                            free(*(*sym_op.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*sym_op.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(sym_op as *mut ::core::ffi::c_void);
    'port_c_scope_11574: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_11698: {
                'port_c_scope_11699: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_11714: {
                            free(*(*pureGsym.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*pureGsym.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(pureGsym as *mut ::core::ffi::c_void);
    'port_c_scope_11576: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num_max {
            'port_c_scope_11667: {
                free(*trans_op_vec.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(trans_op_vec as *mut ::core::ffi::c_void);
    'port_c_scope_11578: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num + 2 as ::core::ffi::c_int {
            'port_c_scope_11634: {
                free(*atomic_position.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(atomic_position as *mut ::core::ffi::c_void);
    'port_c_scope_11580: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num + 2 as ::core::ffi::c_int {
            'port_c_scope_11600: {
                free(*ptran_vec.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(ptran_vec as *mut ::core::ffi::c_void);
    free(atom_species as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Cal_Cell_Volume(
    mut lattice_vector: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut omega: ::core::ffi::c_double = 0.;
    omega = 0.0f64;
    'port_c_scope_16218: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16226: {
                omega = omega
                    + *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                        .offset(i as isize)
                        * (*(*lattice_vector.offset(1 as ::core::ffi::c_int as isize)).offset(
                            ((i + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int) as isize,
                        ) * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize)).offset(
                            ((i + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int) as isize,
                        ) - *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize)).offset(
                            ((i + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int) as isize,
                        ) * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                            .offset(
                                ((i + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int) as isize,
                            ));
            }
            i += 1;
        }
    }
    return omega;
}
#[no_mangle]
pub unsafe extern "C" fn Cal_Reciprocal_Vectors(
    mut latt_vec: *mut *mut ::core::ffi::c_double,
    mut rec_latt_vec: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut omega: ::core::ffi::c_double = 0.;
    omega = 0.0f64;
    omega = Cal_Cell_Volume(latt_vec);
    'port_c_scope_16050: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16055: {
                'port_c_scope_16056: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_16060: {
                            *(*rec_latt_vec.offset(i as isize)).offset(j as isize) =
                                *(*latt_vec.offset(
                                    ((i + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    ((j + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ) * *(*latt_vec.offset(
                                    ((i + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    ((j + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ) - *(*latt_vec.offset(
                                    ((i + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    ((j + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ) * *(*latt_vec.offset(
                                    ((i + 2 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    ((j + 1 as ::core::ffi::c_int) % 3 as ::core::ffi::c_int)
                                        as isize,
                                );
                            *(*rec_latt_vec.offset(i as isize)).offset(j as isize) =
                                *(*rec_latt_vec.offset(i as isize)).offset(j as isize)
                                    * 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                    * CGlobals::pi
                                    / omega;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Atomic_Coordinates_Transform(
    mut Read_in_Atom_Pos: *mut *mut ::core::ffi::c_double,
    mut atomic_position: *mut *mut ::core::ffi::c_double,
    mut atom_num: ::core::ffi::c_int,
    mut Read_in_Lattice: *mut *mut ::core::ffi::c_double,
    mut lattice_vector: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rec_latt_vec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    rec_latt_vec = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_37499: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_37957: {
                let fresh62 = &raw mut *rec_latt_vec.offset(i as isize);
                *fresh62 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Cal_Reciprocal_Vectors(lattice_vector, rec_latt_vec);
    'port_c_scope_37501: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_37900: {
                'port_c_scope_37901: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_37905: {
                            *(*rec_latt_vec.offset(i as isize)).offset(j as isize) =
                                *(*rec_latt_vec.offset(i as isize)).offset(j as isize)
                                    / 2.0f64
                                    / CGlobals::pi;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_37502: {
        i = 0 as ::core::ffi::c_int;
        while i < atom_num {
            'port_c_scope_37539: {
                r[0 as ::core::ffi::c_int as usize] = *(*Read_in_Lattice
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    * *(*Read_in_Atom_Pos.offset(i as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                r[1 as ::core::ffi::c_int as usize] = *(*Read_in_Lattice
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    * *(*Read_in_Atom_Pos.offset(i as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                r[2 as ::core::ffi::c_int as usize] = *(*Read_in_Lattice
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                    * *(*Read_in_Atom_Pos.offset(i as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                    + *(*Read_in_Lattice.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*Read_in_Atom_Pos.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                *(*atomic_position.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*rec_latt_vec.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * r[0 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * r[1 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            * r[2 as ::core::ffi::c_int as usize];
                *(*atomic_position.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*rec_latt_vec.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * r[0 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * r[1 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            * r[2 as ::core::ffi::c_int as usize];
                *(*atomic_position.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*rec_latt_vec.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * r[0 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * r[1 as ::core::ffi::c_int as usize]
                        + *(*rec_latt_vec.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            * r[2 as ::core::ffi::c_int as usize];
            }
            i += 1;
        }
    }
    'port_c_scope_37503: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_37516: {
                free(*rec_latt_vec.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rec_latt_vec as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Symmetry_Operation_Transform(
    mut InputSymop: *mut *mut *mut ::core::ffi::c_int,
    mut OutputSymop: *mut *mut *mut ::core::ffi::c_int,
    mut op_num: ::core::ffi::c_int,
    mut In_Lattice: *mut *mut ::core::ffi::c_double,
    mut Out_Lattice: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut ibi: ::core::ffi::c_int = 0;
    let mut Isym: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut Osym: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut rIn: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut rOut: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut adbi: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut bdai: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut prod: [[::core::ffi::c_double; 3]; 3] = [[0.; 3]; 3];
    let mut sum: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_char = 0;
    rIn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    rOut = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_15331: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16330: {
                let fresh28 = &raw mut *rOut.offset(i as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh29 = &raw mut *rIn.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Cal_Reciprocal_Vectors(In_Lattice, rIn);
    Cal_Reciprocal_Vectors(Out_Lattice, rOut);
    'port_c_scope_15334: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15937: {
                'port_c_scope_15938: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_15942: {
                            *(*rIn.offset(i as isize)).offset(j as isize) =
                                *(*rIn.offset(i as isize)).offset(j as isize)
                                    / 2.0f64
                                    / CGlobals::pi;
                            *(*rOut.offset(i as isize)).offset(j as isize) =
                                *(*rOut.offset(i as isize)).offset(j as isize)
                                    / 2.0f64
                                    / CGlobals::pi;
                            Isym[i as usize][j as usize] = 0.0f64;
                            Osym[i as usize][j as usize] = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15335: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15844: {
                'port_c_scope_15845: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_15849: {
                            bdai[i as usize][j as usize] = *(*Out_Lattice.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*rIn.offset(j as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                + *(*Out_Lattice.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*rIn.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                + *(*Out_Lattice.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*rIn.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15336: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15751: {
                'port_c_scope_15752: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_15756: {
                            adbi[i as usize][j as usize] = *(*In_Lattice.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*rOut.offset(j as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                + *(*In_Lattice.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*rOut.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                + *(*In_Lattice.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*rOut.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_15337: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            'port_c_scope_15392: {
                'port_c_scope_15393: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_15694: {
                            'port_c_scope_15695: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_15699: {
                                        Isym[i as usize][j as usize] =
                                            *(*(*InputSymop.offset(k as isize)).offset(i as isize))
                                                .offset(j as isize)
                                                as ::core::ffi::c_double;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15394: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_15613: {
                            'port_c_scope_15614: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_15618: {
                                        sum = 0.0f64;
                                        'port_c_scope_15620: {
                                            kk = 0 as ::core::ffi::c_int;
                                            while kk < 3 as ::core::ffi::c_int {
                                                'port_c_scope_15637: {
                                                    sum = sum
                                                        + bdai[i as usize][kk as usize]
                                                            * Isym[kk as usize][j as usize];
                                                }
                                                kk += 1;
                                            }
                                        }
                                        prod[i as usize][j as usize] = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15395: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_15530: {
                            'port_c_scope_15531: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_15535: {
                                        sum = 0.0f64;
                                        'port_c_scope_15537: {
                                            kk = 0 as ::core::ffi::c_int;
                                            while kk < 3 as ::core::ffi::c_int {
                                                'port_c_scope_15555: {
                                                    sum = sum
                                                        + prod[i as usize][kk as usize]
                                                            * adbi[kk as usize][j as usize];
                                                }
                                                kk += 1;
                                            }
                                        }
                                        Osym[i as usize][j as usize] = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_15396: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_15400: {
                            'port_c_scope_15401: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_15405: {
                                        if fabs(Osym[i as usize][j as usize] - 1.0f64)
                                            < CGlobals::smallvalue
                                        {
                                            'port_c_scope_15483: {
                                                Osym[i as usize][j as usize] = 1.0f64;
                                            }
                                        }
                                        if fabs(Osym[i as usize][j as usize] + 1.0f64)
                                            < CGlobals::smallvalue
                                        {
                                            'port_c_scope_15451: {
                                                Osym[i as usize][j as usize] = -1.0f64;
                                            }
                                        }
                                        *(*(*OutputSymop.offset(k as isize)).offset(i as isize))
                                            .offset(j as isize) =
                                            Osym[i as usize][j as usize] as ::core::ffi::c_int;
                                        Osym[i as usize][j as usize] = 0.0f64;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_15338: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_15358: {
                free(*rOut.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rIn.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rIn as *mut ::core::ffi::c_void);
    free(rOut as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Chk_Shorter_Lattice_Vector(mut rlatt: *mut *mut ::core::ffi::c_double) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut shorter: ::core::ffi::c_int = 0;
    let mut abc: [::core::ffi::c_double; 3] = [0.; 3];
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut ax: ::core::ffi::c_double = 0.;
    let mut ay: ::core::ffi::c_double = 0.;
    let mut az: ::core::ffi::c_double = 0.;
    let mut bx: ::core::ffi::c_double = 0.;
    let mut by: ::core::ffi::c_double = 0.;
    let mut bz: ::core::ffi::c_double = 0.;
    let mut cx: ::core::ffi::c_double = 0.;
    let mut cy: ::core::ffi::c_double = 0.;
    let mut cz: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut absv: ::core::ffi::c_double = 0.;
    ax =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    ay =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    az =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    bx =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    by =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    bz =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    cx =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    cy =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    cz =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    'port_c_scope_32368: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_34513: {
                abc[k as usize] = sqrt(
                    *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        * *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        + *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                            * *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                        + *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize)
                            * *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize),
                );
            }
            k += 1;
        }
    }
    a = abc[0 as ::core::ffi::c_int as usize];
    b = abc[1 as ::core::ffi::c_int as usize];
    c = abc[2 as ::core::ffi::c_int as usize];
    dx = bx - cx;
    dy = by - cy;
    dz = bz - cz;
    alpha = acos((b * b + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * b * c));
    dx = ax - cx;
    dy = ay - cy;
    dz = az - cz;
    beta = acos((a * a + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * c));
    dx = ax - bx;
    dy = ay - by;
    dz = az - bz;
    gamma = acos((a * a + b * b - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * b));
    shorter = 1 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    j = 0 as ::core::ffi::c_int;
    while shorter == 1 as ::core::ffi::c_int {
        'port_c_scope_32821: {
            shorter = 0 as ::core::ffi::c_int;
            'port_c_scope_32823: {
                k = 0 as ::core::ffi::c_int;
                while k < 3 as ::core::ffi::c_int {
                    'port_c_scope_32827: {
                        j = 0 as ::core::ffi::c_int;
                        while 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                            i += 1;
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            absv = sqrt(
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*rlatt.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                            );
                            if absv > abc[k as usize] + CGlobals::smallvalue {
                                break;
                            }
                            if absv < abc[k as usize] - CGlobals::smallvalue {
                                'port_c_scope_34046: {
                                    shorter = 1 as ::core::ffi::c_int;
                                    abc[k as usize] = absv;
                                }
                            }
                            j = 1 as ::core::ffi::c_int;
                        }
                        i += 1;
                        *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 1 as ::core::ffi::c_int + k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(0 as ::core::ffi::c_int as isize);
                        *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 1 as ::core::ffi::c_int + k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(1 as ::core::ffi::c_int as isize);
                        *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 1 as ::core::ffi::c_int + k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(2 as ::core::ffi::c_int as isize);
                        while j == 0 as ::core::ffi::c_int {
                            i += 1;
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            absv = sqrt(
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*rlatt.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                            );
                            if absv > abc[k as usize] + CGlobals::smallvalue {
                                break;
                            }
                            if absv < abc[k as usize] - CGlobals::smallvalue {
                                'port_c_scope_33692: {
                                    shorter = 1 as ::core::ffi::c_int;
                                    abc[k as usize] = absv;
                                }
                            }
                        }
                        if j == 0 as ::core::ffi::c_int {
                            'port_c_scope_33561: {
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 1 as ::core::ffi::c_int
                                            + k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            }
                        }
                        j = 0 as ::core::ffi::c_int;
                        while 1 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                            i += 1;
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            absv = sqrt(
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*rlatt.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                            );
                            if absv > abc[k as usize] + CGlobals::smallvalue {
                                break;
                            }
                            if absv < abc[k as usize] - CGlobals::smallvalue {
                                'port_c_scope_33334: {
                                    shorter = 1 as ::core::ffi::c_int;
                                    abc[k as usize] = absv;
                                }
                            }
                            j = 1 as ::core::ffi::c_int;
                        }
                        i += 1;
                        *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 2 as ::core::ffi::c_int - k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(0 as ::core::ffi::c_int as isize);
                        *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 2 as ::core::ffi::c_int - k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(1 as ::core::ffi::c_int as isize);
                        *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize)
                                + *(*rlatt.offset(
                                    ((k + 2 as ::core::ffi::c_int - k % 2 as ::core::ffi::c_int)
                                        % 3 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(2 as ::core::ffi::c_int as isize);
                        while j == 0 as ::core::ffi::c_int {
                            i += 1;
                            *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            absv = sqrt(
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*rlatt.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                    + *(*rlatt.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * *(*rlatt.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                            );
                            if absv > abc[k as usize] + CGlobals::smallvalue {
                                break;
                            }
                            if absv < abc[k as usize] - CGlobals::smallvalue {
                                'port_c_scope_32977: {
                                    shorter = 1 as ::core::ffi::c_int;
                                    abc[k as usize] = absv;
                                }
                            }
                        }
                        if j == 0 as ::core::ffi::c_int {
                            'port_c_scope_32845: {
                                *(*rlatt.offset(k as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                *(*rlatt.offset(k as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                *(*rlatt.offset(k as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*rlatt
                                    .offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*rlatt.offset(
                                        ((k + 2 as ::core::ffi::c_int
                                            - k % 2 as ::core::ffi::c_int)
                                            % 3 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
    }
    ax =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    ay =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    az =
        *(*rlatt.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    bx =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    by =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    bz =
        *(*rlatt.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    cx =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize);
    cy =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize);
    cz =
        *(*rlatt.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize);
    'port_c_scope_32397: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_32652: {
                abc[k as usize] = sqrt(
                    *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        * *(*rlatt.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize)
                        + *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                            * *(*rlatt.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize)
                        + *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize)
                            * *(*rlatt.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize),
                );
            }
            k += 1;
        }
    }
    a = abc[0 as ::core::ffi::c_int as usize];
    b = abc[1 as ::core::ffi::c_int as usize];
    c = abc[2 as ::core::ffi::c_int as usize];
    dx = bx - cx;
    dy = by - cy;
    dz = bz - cz;
    alpha = acos((b * b + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * b * c));
    dx = ax - cx;
    dy = ay - cy;
    dz = az - cz;
    beta = acos((a * a + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * c));
    dx = ax - bx;
    dy = ay - by;
    dz = az - bz;
    gamma = acos((a * a + b * b - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * b));
}
#[no_mangle]
pub unsafe extern "C" fn Bravais_Type(
    mut lattice_vector: *mut *mut ::core::ffi::c_double,
    mut cell_parameters: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut cell_volume: ::core::ffi::c_double = 0.;
    let mut ax: ::core::ffi::c_double = 0.;
    let mut ay: ::core::ffi::c_double = 0.;
    let mut az: ::core::ffi::c_double = 0.;
    let mut bx: ::core::ffi::c_double = 0.;
    let mut by: ::core::ffi::c_double = 0.;
    let mut bz: ::core::ffi::c_double = 0.;
    let mut cx: ::core::ffi::c_double = 0.;
    let mut cy: ::core::ffi::c_double = 0.;
    let mut cz: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut bravais_type: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ch: ::core::ffi::c_char = 0;
    bravais_type = 15 as ::core::ffi::c_int;
    cell_volume = Cal_Cell_Volume(lattice_vector);
    if fabs(cell_volume) < CGlobals::smallvalue * CGlobals::smallvalue * CGlobals::smallvalue {
        'port_c_scope_31674: {
            printf(
                b"WARNING!!! The volume of given lattice is too small.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if cell_volume < 0.0f64 {
        'port_c_scope_31506: {
            *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(0 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(1 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(2 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(2 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
            *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize) = -*(*lattice_vector
                .offset(2 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
        }
    }
    ax = *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    ay = *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize);
    az = *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize);
    bx = *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    by = *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize);
    bz = *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize);
    cx = *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    cy = *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize);
    cz = *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize);
    a = sqrt(ax * ax + ay * ay + az * az);
    b = sqrt(bx * bx + by * by + bz * bz);
    c = sqrt(cx * cx + cy * cy + cz * cz);
    dx = bx - cx;
    dy = by - cy;
    dz = bz - cz;
    alpha = acos((b * b + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * b * c));
    dx = ax - cx;
    dy = ay - cy;
    dz = az - cz;
    beta = acos((a * a + c * c - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * c));
    dx = ax - bx;
    dy = ay - by;
    dz = az - bz;
    gamma = acos((a * a + b * b - dx * dx - dy * dy - dz * dz) / (2.0f64 * a * b));
    'port_c_scope_28906: {
        i = 0 as ::core::ffi::c_int;
        while i < 6 as ::core::ffi::c_int {
            'port_c_scope_31134: {
                *cell_parameters.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    *cell_parameters.offset(3 as ::core::ffi::c_int as isize) =
        CGlobals::pi / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
    *cell_parameters.offset(4 as ::core::ffi::c_int as isize) =
        CGlobals::pi / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
    *cell_parameters.offset(5 as ::core::ffi::c_int as isize) =
        CGlobals::pi / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
    if fabs(alpha - beta) < CGlobals::smallvalue && fabs(alpha - gamma) < CGlobals::smallvalue {
        'port_c_scope_29024: {
            if fabs(alpha - CGlobals::pi / 2.0f64) < CGlobals::smallvalue {
                'port_c_scope_30821: {
                    if fabs(a - b) < CGlobals::smallvalue && fabs(b - c) < CGlobals::smallvalue {
                        'port_c_scope_30941: {
                            bravais_type = 1 as ::core::ffi::c_int;
                            *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                        }
                    } else if fabs(a - b) < CGlobals::smallvalue {
                        'port_c_scope_30944: {
                            bravais_type = 5 as ::core::ffi::c_int;
                            *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                            *cell_parameters.offset(2 as ::core::ffi::c_int as isize) = c / a;
                        }
                    } else if c - b > CGlobals::smallvalue && b - a > CGlobals::smallvalue {
                        'port_c_scope_30947: {
                            bravais_type = 8 as ::core::ffi::c_int;
                            *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                            *cell_parameters.offset(1 as ::core::ffi::c_int as isize) = b / a;
                            *cell_parameters.offset(2 as ::core::ffi::c_int as isize) = c / a;
                        }
                    }
                }
            } else {
                'port_c_scope_30822: {
                    if fabs(a - b) < CGlobals::smallvalue && fabs(b - c) < CGlobals::smallvalue {
                        'port_c_scope_30825: {
                            if fabs(cos(alpha) - 1.0f64 / 2.0f64) < CGlobals::smallvalue {
                                'port_c_scope_30828: {
                                    bravais_type = 3 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) =
                                        sqrt(2.0f64) * a;
                                }
                            } else if fabs(cos(alpha) + 1.0f64 / 3.0f64) < CGlobals::smallvalue {
                                'port_c_scope_30831: {
                                    bravais_type = 2 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) =
                                        2.0f64 * a / sqrt(3.0f64);
                                }
                            } else {
                                'port_c_scope_30832: {
                                    bravais_type = 7 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                                    *cell_parameters.offset(3 as ::core::ffi::c_int as isize) =
                                        alpha;
                                }
                            }
                        }
                    }
                }
            }
        }
    } else if fabs(beta - gamma) < CGlobals::smallvalue {
        'port_c_scope_29027: {}
    } else if fabs(alpha - beta) < CGlobals::smallvalue {
        'port_c_scope_29030: {
            if fabs(alpha - CGlobals::pi / 2.0f64) < CGlobals::smallvalue {
                'port_c_scope_30039: {
                    if fabs(a - b) < CGlobals::smallvalue {
                        'port_c_scope_30465: {
                            if fabs(cos(gamma) + 1.0f64 / 2.0f64) < CGlobals::smallvalue {
                                'port_c_scope_30633: {
                                    bravais_type = 4 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                                    *cell_parameters.offset(2 as ::core::ffi::c_int as isize) =
                                        c / a;
                                }
                            } else {
                                'port_c_scope_30634: {
                                    if cos(gamma) < -1.0f64 * CGlobals::smallvalue {
                                        'port_c_scope_30637: {
                                            bravais_type = 11 as ::core::ffi::c_int;
                                            *cell_parameters
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                sqrt(a * a + b * b + 2.0f64 * a * b * cos(gamma));
                                            *cell_parameters
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                sqrt(a * a + b * b - 2.0f64 * a * b * cos(gamma))
                                                    / *cell_parameters
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                            *cell_parameters
                                                .offset(2 as ::core::ffi::c_int as isize) = c
                                                / *cell_parameters
                                                    .offset(0 as ::core::ffi::c_int as isize);
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        'port_c_scope_30466: {
                            if cos(gamma) < -1.0f64 * CGlobals::smallvalue
                                && a - b > CGlobals::smallvalue
                            {
                                'port_c_scope_30469: {
                                    bravais_type = 12 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = b;
                                    *cell_parameters.offset(1 as ::core::ffi::c_int as isize) =
                                        c / b;
                                    *cell_parameters.offset(2 as ::core::ffi::c_int as isize) =
                                        a / b;
                                    *cell_parameters.offset(4 as ::core::ffi::c_int as isize) =
                                        gamma;
                                    cx = *(*lattice_vector
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                    cy = *(*lattice_vector
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                    cz = *(*lattice_vector
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                    ax = *(*lattice_vector
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                    ay = *(*lattice_vector
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                    az = *(*lattice_vector
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                    bx = *(*lattice_vector
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                                    by = *(*lattice_vector
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                    bz = *(*lattice_vector
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_30040: {
                    if fabs(a - b) < CGlobals::smallvalue && fabs(a - c) < CGlobals::smallvalue {
                        'port_c_scope_30043: {
                            if fabs(
                                a * a + c * c + 2.0f64 * a * c * cos(beta)
                                    - (b * b + c * c + 2.0f64 * b * c * cos(alpha)),
                            ) < CGlobals::smallvalue
                                && fabs(
                                    a * a + c * c + 2.0f64 * a * c * cos(beta)
                                        - (a * a + b * b + 2.0f64 * a * b * cos(gamma)),
                                ) > CGlobals::smallvalue
                                && fabs(
                                    c * c
                                        + a * b * cos(gamma)
                                        + a * c * cos(beta)
                                        + b * c * cos(alpha),
                                ) < CGlobals::smallvalue
                            {
                                'port_c_scope_30198: {
                                    bravais_type = 6 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) =
                                        sqrt(c * c + a * a + 2.0f64 * a * c * cos(beta));
                                    *cell_parameters.offset(2 as ::core::ffi::c_int as isize) =
                                        sqrt(b * b + a * a + 2.0f64 * a * b * cos(gamma))
                                            / *cell_parameters
                                                .offset(0 as ::core::ffi::c_int as isize);
                                }
                            }
                        }
                    } else if fabs(a - b) < CGlobals::smallvalue {
                        'port_c_scope_30046: {
                            if cos(alpha) < -1.0f64 * CGlobals::smallvalue
                                && cos(beta) < -1.0f64 * CGlobals::smallvalue
                            {
                                'port_c_scope_30049: {
                                    bravais_type = 13 as ::core::ffi::c_int;
                                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) =
                                        sqrt(b * b + a * a + 2.0f64 * a * b * cos(gamma));
                                    *cell_parameters.offset(1 as ::core::ffi::c_int as isize) =
                                        sqrt(b * b + a * a - 2.0f64 * a * b * cos(gamma))
                                            / *cell_parameters
                                                .offset(0 as ::core::ffi::c_int as isize);
                                    *cell_parameters.offset(2 as ::core::ffi::c_int as isize) = c
                                        / *cell_parameters.offset(0 as ::core::ffi::c_int as isize);
                                    *cell_parameters.offset(4 as ::core::ffi::c_int as isize) =
                                        acos(cos(alpha) / cos(gamma / 2.0f64));
                                }
                            }
                        }
                    }
                }
            }
        }
    } else if fabs(gamma - beta) < CGlobals::smallvalue {
        'port_c_scope_29033: {}
    } else {
        'port_c_scope_29034: {
            if fabs(a - b) < CGlobals::smallvalue && fabs(b - c) < CGlobals::smallvalue {
                'port_c_scope_29037: {
                    if fabs(c * c + a * b * cos(gamma) + a * c * cos(beta) + b * c * cos(alpha))
                        < CGlobals::smallvalue
                        && a * a + c * c + 2.0f64 * a * c * cos(beta)
                            - (c * c + b * b + 2.0f64 * c * b * cos(alpha))
                            > CGlobals::smallvalue
                        && a * a + b * b + 2.0f64 * a * b * cos(gamma)
                            - (a * a + c * c + 2.0f64 * a * c * cos(beta))
                            > CGlobals::smallvalue
                    {
                        'port_c_scope_29726: {
                            bravais_type = 9 as ::core::ffi::c_int;
                            *cell_parameters.offset(0 as ::core::ffi::c_int as isize) =
                                sqrt(c * c + b * b + 2.0f64 * c * b * cos(alpha));
                            *cell_parameters.offset(1 as ::core::ffi::c_int as isize) =
                                sqrt(c * c + a * a + 2.0f64 * c * a * cos(beta))
                                    / *cell_parameters.offset(0 as ::core::ffi::c_int as isize);
                            *cell_parameters.offset(2 as ::core::ffi::c_int as isize) =
                                sqrt(b * b + a * a + 2.0f64 * b * a * cos(gamma))
                                    / *cell_parameters.offset(0 as ::core::ffi::c_int as isize);
                        }
                    }
                }
            } else if fabs(sqrt(b * b + c * c - 2.0f64 * b * c * cos(alpha)) - a)
                < CGlobals::smallvalue
                && fabs(sqrt(a * a + c * c - 2.0f64 * a * c * cos(beta)) - b) < CGlobals::smallvalue
                && fabs(sqrt(b * b + a * a - 2.0f64 * b * a * cos(gamma)) - c)
                    < CGlobals::smallvalue
                && fabs(
                    (ax + bx - cx) * (ax + bx - cx)
                        + (ay + by - cy) * (ay + by - cy)
                        + (az + bz - cz) * (az + bz - cz)
                        - (ax + cx - bx) * (ax + cx - bx)
                        - (ay + cy - by) * (ay + cy - by)
                        - (az + cz - bz) * (az + cz - bz),
                ) > CGlobals::smallvalue
                && fabs(
                    (ax + cx - bx) * (ax + cx - bx)
                        + (ay + cy - by) * (ay + cy - by)
                        + (az + cz - bz) * (az + cz - bz)
                        - (bx + cx - ax) * (bx + cx - ax)
                        - (by + cy - ay) * (by + cy - ay)
                        - (bz + cz - az) * (bz + cz - az),
                ) > CGlobals::smallvalue
            {
                'port_c_scope_29040: {
                    bravais_type = 10 as ::core::ffi::c_int;
                    *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = sqrt(
                        a * a + b * b + c * c + 2.0f64 * b * c * cos(alpha)
                            - 2.0f64 * a * b * cos(gamma)
                            - 2.0f64 * a * c * cos(beta),
                    );
                    *cell_parameters.offset(1 as ::core::ffi::c_int as isize) = sqrt(
                        a * a + b * b + c * c + 2.0f64 * a * c * cos(beta)
                            - 2.0f64 * b * c * cos(alpha)
                            - 2.0f64 * a * b * cos(gamma),
                    )
                        / *cell_parameters.offset(0 as ::core::ffi::c_int as isize);
                    *cell_parameters.offset(2 as ::core::ffi::c_int as isize) = sqrt(
                        a * a + b * b + c * c + 2.0f64 * a * b * cos(gamma)
                            - 2.0f64 * a * c * cos(beta)
                            - 2.0f64 * b * c * cos(alpha),
                    )
                        / *cell_parameters.offset(0 as ::core::ffi::c_int as isize);
                }
            } else {
                'port_c_scope_29041: {
                    if cos(gamma) > cos(beta)
                        && cos(beta) > cos(alpha)
                        && cos(alpha) > CGlobals::smallvalue
                    {
                        'port_c_scope_29044: {
                            bravais_type = 14 as ::core::ffi::c_int;
                            *cell_parameters.offset(0 as ::core::ffi::c_int as isize) = a;
                            *cell_parameters.offset(1 as ::core::ffi::c_int as isize) = b / a;
                            *cell_parameters.offset(2 as ::core::ffi::c_int as isize) = c / a;
                            *cell_parameters.offset(3 as ::core::ffi::c_int as isize) = alpha;
                            *cell_parameters.offset(4 as ::core::ffi::c_int as isize) = beta;
                            *cell_parameters.offset(5 as ::core::ffi::c_int as isize) = gamma;
                        }
                    }
                }
            }
        }
    }
    *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = ax;
    *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = ay;
    *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = az;
    *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = bx;
    *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = by;
    *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = bz;
    *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = cx;
    *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = cy;
    *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = cz;
    return bravais_type;
}
#[no_mangle]
pub unsafe extern "C" fn Finding_Bravais_Lattice_Type(
    mut lattice_vector: *mut *mut ::core::ffi::c_double,
    mut cell_parameters: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut bravais_type1st: ::core::ffi::c_int = 0;
    let mut bravais_type: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut pcell_brav: ::core::ffi::c_int = 0;
    let mut L11: ::core::ffi::c_int = 0;
    let mut L12: ::core::ffi::c_int = 0;
    let mut L13: ::core::ffi::c_int = 0;
    let mut L21: ::core::ffi::c_int = 0;
    let mut L22: ::core::ffi::c_int = 0;
    let mut L23: ::core::ffi::c_int = 0;
    let mut L31: ::core::ffi::c_int = 0;
    let mut L32: ::core::ffi::c_int = 0;
    let mut L33: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut ID2: ::core::ffi::c_int = 0;
    let mut ID3: ::core::ffi::c_int = 0;
    let mut ID4: ::core::ffi::c_int = 0;
    let mut ID5: ::core::ffi::c_int = 0;
    let mut pcell_parameters: [::core::ffi::c_double; 6] = [0.; 6];
    let mut con_cell: [::core::ffi::c_double; 6] = [0.; 6];
    let mut cos1: ::core::ffi::c_double = 0.;
    let mut cos2: ::core::ffi::c_double = 0.;
    let mut cos3: ::core::ffi::c_double = 0.;
    let mut latt1st: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut rlatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut platt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut newlatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    rlatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    platt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    newlatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    latt1st = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_28282: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_35015: {
                let fresh58 = &raw mut *platt.offset(i as isize);
                *fresh58 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh59 = &raw mut *rlatt.offset(i as isize);
                *fresh59 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh60 = &raw mut *newlatt.offset(i as isize);
                *fresh60 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                let fresh61 = &raw mut *latt1st.offset(i as isize);
                *fresh61 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_28283: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_34908: {
                'port_c_scope_34909: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_34913: {
                            *(*rlatt.offset(i as isize)).offset(j as isize) =
                                *(*lattice_vector.offset(i as isize)).offset(j as isize);
                            *(*latt1st.offset(i as isize)).offset(j as isize) =
                                *(*lattice_vector.offset(i as isize)).offset(j as isize);
                            *(*platt.offset(i as isize)).offset(j as isize) =
                                *(*lattice_vector.offset(i as isize)).offset(j as isize);
                            *(*newlatt.offset(i as isize)).offset(j as isize) =
                                *(*lattice_vector.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_34847: {
            printf(b"Original lattice vectors are:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_34849: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_34853: {
                        printf(
                            b"A%1d (%5.2f, %5.2f, %5.2f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*lattice_vector.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*lattice_vector.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*lattice_vector.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    bravais_type1st = Bravais_Type(latt1st, cell_parameters);
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_34705: {
            if (0 as ::core::ffi::c_int) < bravais_type1st
                && bravais_type1st < 15 as ::core::ffi::c_int
            {
                'port_c_scope_34708: {
                    printf(
                        b"In subroutine Bravais_Type, it is found the Lattice is %d\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        bravais_type1st,
                    );
                    printf(b"Cell parameters are\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_34711: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 6 as ::core::ffi::c_int {
                            'port_c_scope_34715: {
                                if *cell_parameters.offset(i as isize) != 0.0f64 {
                                    'port_c_scope_34718: {
                                        if i == 0 as ::core::ffi::c_int {
                                            'port_c_scope_34721: {
                                                printf(
                                                    b"Lattice parameter %d is %10.5f\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    i,
                                                    *cell_parameters.offset(i as isize),
                                                );
                                            }
                                        } else if i == 1 as ::core::ffi::c_int
                                            || i == 2 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_34724: {
                                                printf(
                                                    b"Lattice parameter %d is %10.5f\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    i,
                                                    *cell_parameters.offset(i as isize)
                                                        * *cell_parameters.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ),
                                                );
                                            }
                                        } else {
                                            'port_c_scope_34725: {
                                                printf(
                                                    b"Angle %d information is %10.5f, cosin is %10.5f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i,
                                                    *cell_parameters.offset(i as isize) / CGlobals::pi * 180.0f64,
                                                    cos(*cell_parameters.offset(i as isize)),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    'port_c_scope_28287: {
        i = 0 as ::core::ffi::c_int;
        while i < 6 as ::core::ffi::c_int {
            'port_c_scope_34683: {
                con_cell[i as usize] = *cell_parameters.offset(i as isize);
            }
            i += 1;
        }
    }
    Chk_Shorter_Lattice_Vector(rlatt);
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_32287: {
            printf(
                b"The possible shortest lattice vectors are:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_32289: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_32293: {
                        printf(
                            b"A%1d (%5.2f, %5.2f, %5.2f)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *(*rlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*rlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    bravais_type = bravais_type1st;
    cos1 = 1.0f64;
    cos2 = 1.0f64;
    cos3 = 1.0f64;
    'port_c_scope_28294: {
        L33 = -(2 as ::core::ffi::c_int);
        while L33 < 3 as ::core::ffi::c_int {
            'port_c_scope_28602: {
                'port_c_scope_28603: {
                    L32 = -(2 as ::core::ffi::c_int);
                    while L32 < 3 as ::core::ffi::c_int {
                        'port_c_scope_28607: {
                            'port_c_scope_28608: {
                                L31 = -(2 as ::core::ffi::c_int);
                                while L31 < 3 as ::core::ffi::c_int {
                                    'port_c_scope_28612: {
                                        'port_c_scope_28613: {
                                            L23 = -(2 as ::core::ffi::c_int);
                                            while L23 < 3 as ::core::ffi::c_int {
                                                'port_c_scope_28617: {
                                                    'port_c_scope_28618: {
                                                        L22 = -(2 as ::core::ffi::c_int);
                                                        while L22 < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_28622: {
                                                                ID1 = L22 * L33 - L23 * L32;
                                                                'port_c_scope_28624: {
                                                                    L21 =
                                                                        -(2 as ::core::ffi::c_int);
                                                                    while L21
                                                                        < 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_28628: {
                                                                            ID2 = L23 * L31
                                                                                - L21 * L33;
                                                                            ID3 = L21 * L32
                                                                                - L22 * L31;
                                                                            'port_c_scope_28631: {
                                                                                L13 = -(2 as ::core::ffi::c_int);
                                                                                while L13 < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_28635: {
                                                                                        ID4 = L13 * ID3;
                                                                                        'port_c_scope_28637: {
                                                                                            L12 = -(2 as ::core::ffi::c_int);
                                                                                            while L12 < 3 as ::core::ffi::c_int {
                                                                                                'port_c_scope_28641: {
                                                                                                    ID5 = L12 * ID2 + ID4;
                                                                                                    'port_c_scope_28643: {
                                                                                                        L11 = -(2 as ::core::ffi::c_int);
                                                                                                        while L11 < 3 as ::core::ffi::c_int {
                                                                                                            'port_c_scope_28647: {
                                                                                                                if L11 * ID1 + ID5 == 1 as ::core::ffi::c_int {
                                                                                                                    'port_c_scope_28650: {
                                                                                                                        *(*platt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize) = L11
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L12 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L13 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(1 as ::core::ffi::c_int as isize) = L11
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L12 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L13 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(2 as ::core::ffi::c_int as isize) = L11
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L12 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L13 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize) = L21
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L22 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L23 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(1 as ::core::ffi::c_int as isize) = L21
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L22 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L23 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(2 as ::core::ffi::c_int as isize) = L21
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L22 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L23 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(0 as ::core::ffi::c_int as isize) = L31
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L32 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                            + L33 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(0 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(1 as ::core::ffi::c_int as isize) = L31
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L32 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                                                                                            + L33 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                                                        *(*platt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                            .offset(2 as ::core::ffi::c_int as isize) = L31
                                                                                                                            as ::core::ffi::c_double
                                                                                                                            * *(*rlatt.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L32 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                                                                                            + L33 as ::core::ffi::c_double
                                                                                                                                * *(*rlatt.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                                                        pcell_brav = Bravais_Type(
                                                                                                                            platt,
                                                                                                                            &raw mut pcell_parameters as *mut ::core::ffi::c_double,
                                                                                                                        );
                                                                                                                        if pcell_brav < bravais_type
                                                                                                                            || pcell_brav == bravais_type
                                                                                                                                && (fabs(
                                                                                                                                    cos(pcell_parameters[3 as ::core::ffi::c_int as usize]),
                                                                                                                                ) < cos1 - CGlobals::smallvalue
                                                                                                                                    && fabs(
                                                                                                                                        cos(pcell_parameters[4 as ::core::ffi::c_int as usize]),
                                                                                                                                    ) < cos2 - CGlobals::smallvalue
                                                                                                                                    && fabs(
                                                                                                                                        cos(pcell_parameters[5 as ::core::ffi::c_int as usize]),
                                                                                                                                    ) < cos3 - CGlobals::smallvalue)
                                                                                                                        {
                                                                                                                            'port_c_scope_28663: {
                                                                                                                                bravais_type = pcell_brav;
                                                                                                                                'port_c_scope_28665: {
                                                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                                                    while i < 3 as ::core::ffi::c_int {
                                                                                                                                        'port_c_scope_28740: {
                                                                                                                                            'port_c_scope_28741: {
                                                                                                                                                j = 0 as ::core::ffi::c_int;
                                                                                                                                                while j < 3 as ::core::ffi::c_int {
                                                                                                                                                    'port_c_scope_28745: {
                                                                                                                                                        *(*newlatt.offset(i as isize)).offset(j as isize) = *(*platt
                                                                                                                                                            .offset(i as isize))
                                                                                                                                                            .offset(j as isize);
                                                                                                                                                    }
                                                                                                                                                    j += 1;
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                        i += 1;
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                'port_c_scope_28666: {
                                                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                                                    while i < 6 as ::core::ffi::c_int {
                                                                                                                                        'port_c_scope_28716: {
                                                                                                                                            con_cell[i as usize] = pcell_parameters[i as usize];
                                                                                                                                        }
                                                                                                                                        i += 1;
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                cos1 = fabs(
                                                                                                                                    cos(pcell_parameters[3 as ::core::ffi::c_int as usize]),
                                                                                                                                );
                                                                                                                                cos2 = fabs(
                                                                                                                                    cos(pcell_parameters[4 as ::core::ffi::c_int as usize]),
                                                                                                                                );
                                                                                                                                cos3 = fabs(
                                                                                                                                    cos(pcell_parameters[5 as ::core::ffi::c_int as usize]),
                                                                                                                                );
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            L11 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                L12 += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    L13 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        L21 += 1;
                                                                    }
                                                                }
                                                            }
                                                            L22 += 1;
                                                        }
                                                    }
                                                }
                                                L23 += 1;
                                            }
                                        }
                                    }
                                    L31 += 1;
                                }
                            }
                        }
                        L32 += 1;
                    }
                }
            }
            L33 += 1;
        }
    }
    if bravais_type == bravais_type1st {
        'port_c_scope_28485: {
            ID1 = 0 as ::core::ffi::c_int;
            'port_c_scope_28487: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    if fabs(*cell_parameters.offset(i as isize) - con_cell[i as usize])
                        > CGlobals::smallvalue
                    {
                        ID1 = 1 as ::core::ffi::c_int;
                        break;
                    } else {
                        i += 1;
                    }
                }
            }
            if ID1 == 0 as ::core::ffi::c_int {
                'port_c_scope_28490: {
                    'port_c_scope_28504: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_28508: {
                                'port_c_scope_28509: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 3 as ::core::ffi::c_int {
                                        'port_c_scope_28513: {
                                            *(*newlatt.offset(i as isize)).offset(j as isize) =
                                                *(*latt1st.offset(i as isize)).offset(j as isize);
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
                'port_c_scope_28491: {
                    if debug3 == 1 as ::core::ffi::c_int {
                        'port_c_scope_28494: {
                            printf(
                                b"WARNING!Taking the origianl lattice vectors \nwhile the cell parameters are different from the original ones.\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    'port_c_scope_28296: {
        i = 0 as ::core::ffi::c_int;
        while i < 6 as ::core::ffi::c_int {
            'port_c_scope_28462: {
                *cell_parameters.offset(i as isize) = con_cell[i as usize];
            }
            i += 1;
        }
    }
    'port_c_scope_28297: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_28394: {
                *(*lattice_vector.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*newlatt.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize);
                *(*lattice_vector.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*newlatt.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize);
                *(*lattice_vector.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*newlatt.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize);
            }
            i += 1;
        }
    }
    'port_c_scope_28298: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_28338: {
                free(*platt.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rlatt.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*newlatt.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*latt1st.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(rlatt as *mut ::core::ffi::c_void);
    free(platt as *mut ::core::ffi::c_void);
    free(newlatt as *mut ::core::ffi::c_void);
    free(latt1st as *mut ::core::ffi::c_void);
    return bravais_type;
}
#[no_mangle]
pub unsafe extern "C" fn Matrix_Copy23(
    mut source: *mut *mut ::core::ffi::c_int,
    mut n_source: ::core::ffi::c_int,
    mut symop: *mut *mut *mut ::core::ffi::c_int,
    mut k_symop: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_14394: {
        i = 0 as ::core::ffi::c_int;
        while i < n_source {
            'port_c_scope_14399: {
                'port_c_scope_14400: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n_source {
                        'port_c_scope_14404: {
                            *(*(*symop.offset(k_symop as isize)).offset(i as isize))
                                .offset(j as isize) =
                                *(*source.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Matrix_Copy32(
    mut target: *mut *mut ::core::ffi::c_int,
    mut n_target: ::core::ffi::c_int,
    mut symop: *mut *mut *mut ::core::ffi::c_int,
    mut k_symop: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_14570: {
        i = 0 as ::core::ffi::c_int;
        while i < n_target {
            'port_c_scope_14574: {
                'port_c_scope_14575: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n_target {
                        'port_c_scope_14579: {
                            *(*target.offset(i as isize)).offset(j as isize) =
                                *(*(*symop.offset(k_symop as isize)).offset(i as isize))
                                    .offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Matrix_Copy22(
    mut source: *mut *mut ::core::ffi::c_int,
    mut target: *mut *mut ::core::ffi::c_int,
    mut dim: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_22741: {
        i = 0 as ::core::ffi::c_int;
        while i < dim {
            'port_c_scope_22745: {
                'port_c_scope_22746: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim {
                        'port_c_scope_22750: {
                            *(*target.offset(i as isize)).offset(j as isize) =
                                *(*source.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Matrix_Equal(
    mut m1: *mut *mut ::core::ffi::c_int,
    mut m2: *mut *mut ::core::ffi::c_int,
    mut dim: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_22382: {
        i = 0 as ::core::ffi::c_int;
        while i < dim {
            'port_c_scope_22388: {
                'port_c_scope_22389: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim {
                        'port_c_scope_22393: {
                            if *(*m1.offset(i as isize)).offset(j as isize)
                                != *(*m2.offset(i as isize)).offset(j as isize)
                            {
                                'port_c_scope_22396: {
                                    return 0 as ::core::ffi::c_int;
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
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn Matrix_Productor(
    mut dim: ::core::ffi::c_int,
    mut m1: *mut *mut ::core::ffi::c_int,
    mut m2: *mut *mut ::core::ffi::c_int,
    mut pro: *mut *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_int = 0;
    'port_c_scope_14468: {
        i = 0 as ::core::ffi::c_int;
        while i < dim {
            'port_c_scope_14473: {
                'port_c_scope_14474: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim {
                        'port_c_scope_14478: {
                            sum = 0 as ::core::ffi::c_int;
                            'port_c_scope_14480: {
                                k = 0 as ::core::ffi::c_int;
                                while k < dim {
                                    'port_c_scope_14500: {
                                        sum += *(*m1.offset(i as isize)).offset(k as isize)
                                            * *(*m2.offset(k as isize)).offset(j as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*pro.offset(i as isize)).offset(j as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Symmtry_Operator_Generation(
    mut symgen: *mut *mut *mut ::core::ffi::c_int,
    mut gen_num: ::core::ffi::c_int,
    mut symop: *mut *mut *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut op_num: ::core::ffi::c_int = 0;
    let mut op_i: ::core::ffi::c_int = 0;
    let mut existing: ::core::ffi::c_int = 0;
    let mut op_count: ::core::ffi::c_int = 0;
    let mut op2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut iden: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut genop: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut exop: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut tmpop: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut tmpop1: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut op_order: ::core::ffi::c_int = 0;
    let mut iorder: ::core::ffi::c_int = 0;
    let mut new1: ::core::ffi::c_int = 0;
    let mut new2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    existing = 0 as ::core::ffi::c_int;
    iden = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    genop = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    exop = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    tmpop = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    tmpop1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22069: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_23269: {
                let fresh53 = &raw mut *iden.offset(i as isize);
                *fresh53 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh54 = &raw mut *genop.offset(i as isize);
                *fresh54 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh55 = &raw mut *exop.offset(i as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh56 = &raw mut *tmpop.offset(i as isize);
                *fresh56 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh57 = &raw mut *tmpop1.offset(i as isize);
                *fresh57 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_22070: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_23186: {
                'port_c_scope_23187: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_23191: {
                            *(*iden.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                            *(*genop.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                            *(*exop.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                            *(*tmpop.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                            *(*tmpop1.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*iden.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*iden.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*iden.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    Matrix_Copy23(
        iden,
        3 as ::core::ffi::c_int,
        symop,
        0 as ::core::ffi::c_int,
    );
    op_num = 1 as ::core::ffi::c_int;
    'port_c_scope_22076: {
        k = 0 as ::core::ffi::c_int;
        while k < gen_num {
            existing = 0 as ::core::ffi::c_int;
            Matrix_Copy32(genop, 3 as ::core::ffi::c_int, symgen, k);
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23065: {
                    printf(
                        b"taking %2d generator\n\0" as *const u8 as *const ::core::ffi::c_char,
                        k,
                    );
                    'port_c_scope_23067: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_23071: {
                                printf(
                                    b"%3d%3d%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*genop.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*genop.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*genop.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                }
            }
            'port_c_scope_22196: {
                op_i = 0 as ::core::ffi::c_int;
                while op_i < op_num {
                    Matrix_Copy32(exop, 3 as ::core::ffi::c_int, symop, op_i);
                    if debug3 == 1 as ::core::ffi::c_int {
                        'port_c_scope_22990: {
                            printf(
                                b"existing symmetry %2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                op_i,
                            );
                            'port_c_scope_22992: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_22996: {
                                        printf(
                                            b"%3d%3d%3d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*exop.offset(i as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                            *(*exop.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            *(*exop.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    if Matrix_Equal(genop, exop, 3 as ::core::ffi::c_int) == 1 as ::core::ffi::c_int
                    {
                        existing = 1 as ::core::ffi::c_int;
                        break;
                    } else {
                        op_i += 1;
                    }
                }
            }
            if !(existing == 1 as ::core::ffi::c_int) {
                Matrix_Productor(3 as ::core::ffi::c_int, genop, iden, exop);
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_22895: {
                        printf(b"after productor\n\0" as *const u8 as *const ::core::ffi::c_char);
                        'port_c_scope_22897: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_22901: {
                                    printf(
                                        b"%3d%3d%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*exop.offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*exop.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*exop.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                }
                'port_c_scope_22200: {
                    iorder = 1 as ::core::ffi::c_int;
                    while iorder < 50 as ::core::ffi::c_int {
                        if Matrix_Equal(exop, iden, 3 as ::core::ffi::c_int)
                            == 1 as ::core::ffi::c_int
                        {
                            op_order = iorder;
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_22863: {
                                    printf(
                                        b"Found the Order is %d\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        op_order,
                                    );
                                }
                            }
                            break;
                        } else {
                            Matrix_Productor(3 as ::core::ffi::c_int, genop, exop, tmpop);
                            Matrix_Copy22(tmpop, exop, 3 as ::core::ffi::c_int);
                            iorder += 1;
                        }
                    }
                }
                op_count = op_num;
                'port_c_scope_22202: {
                    op_i = 0 as ::core::ffi::c_int;
                    while op_i < op_num {
                        'port_c_scope_22528: {
                            Matrix_Copy32(exop, 3 as ::core::ffi::c_int, symop, op_i);
                            'port_c_scope_22530: {
                                iorder = 1 as ::core::ffi::c_int;
                                while iorder < op_order {
                                    'port_c_scope_22546: {
                                        Matrix_Productor(
                                            3 as ::core::ffi::c_int,
                                            genop,
                                            exop,
                                            tmpop,
                                        );
                                        Matrix_Copy22(tmpop, exop, 3 as ::core::ffi::c_int);
                                        'port_c_scope_22549: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < op_num {
                                                Matrix_Copy32(
                                                    tmpop,
                                                    3 as ::core::ffi::c_int,
                                                    symop,
                                                    i,
                                                );
                                                Matrix_Productor(
                                                    3 as ::core::ffi::c_int,
                                                    tmpop,
                                                    exop,
                                                    tmpop1,
                                                );
                                                existing = 0 as ::core::ffi::c_int;
                                                'port_c_scope_22557: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < op_count {
                                                        Matrix_Copy32(
                                                            tmpop,
                                                            3 as ::core::ffi::c_int,
                                                            symop,
                                                            j,
                                                        );
                                                        if Matrix_Equal(
                                                            tmpop,
                                                            tmpop1,
                                                            3 as ::core::ffi::c_int,
                                                        ) == 1 as ::core::ffi::c_int
                                                        {
                                                            existing = 1 as ::core::ffi::c_int;
                                                            break;
                                                        } else {
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                if !(existing == 1 as ::core::ffi::c_int) {
                                                    Matrix_Copy23(
                                                        tmpop1,
                                                        3 as ::core::ffi::c_int,
                                                        symop,
                                                        op_count,
                                                    );
                                                    if debug3 == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_22579: {
                                                            printf(
                                                                b"111found one now is %d\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                op_count + 1 as ::core::ffi::c_int,
                                                            );
                                                            'port_c_scope_22581: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii < 3 as ::core::ffi::c_int {
                                                                    'port_c_scope_22585: {
                                                                        printf(
                                                                            b"%3d%3d%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *(*tmpop1.offset(ii as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize),
                                                                            *(*tmpop1.offset(ii as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize),
                                                                            *(*tmpop1.offset(ii as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize),
                                                                        );
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    op_count += 1;
                                                    if op_count > 48 as ::core::ffi::c_int {
                                                        'port_c_scope_22564: {
                                                            printf(
                                                                b"111Error!Over 48\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            return 0 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    iorder += 1;
                                }
                            }
                            if op_i == 0 as ::core::ffi::c_int {
                                'port_c_scope_22533: {
                                    op2 = op_count;
                                }
                            }
                        }
                        op_i += 1;
                    }
                }
                new1 = op_num;
                new2 = op_count;
                'port_c_scope_22205: {
                    i = 1 as ::core::ffi::c_int;
                    while i < 50 as ::core::ffi::c_int {
                        'port_c_scope_22216: {
                            n = op_num;
                            while n < op2 {
                                'port_c_scope_22242: {
                                    'port_c_scope_22243: {
                                        m = new1;
                                        while m < new2 {
                                            'port_c_scope_22247: {
                                                Matrix_Copy32(
                                                    tmpop,
                                                    3 as ::core::ffi::c_int,
                                                    symop,
                                                    n,
                                                );
                                                Matrix_Copy32(
                                                    tmpop1,
                                                    3 as ::core::ffi::c_int,
                                                    symop,
                                                    m,
                                                );
                                                Matrix_Productor(
                                                    3 as ::core::ffi::c_int,
                                                    tmpop,
                                                    tmpop1,
                                                    exop,
                                                );
                                                existing = 0 as ::core::ffi::c_int;
                                                'port_c_scope_22252: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < op_count {
                                                        Matrix_Copy32(
                                                            tmpop,
                                                            3 as ::core::ffi::c_int,
                                                            symop,
                                                            j,
                                                        );
                                                        if Matrix_Equal(
                                                            tmpop,
                                                            exop,
                                                            3 as ::core::ffi::c_int,
                                                        ) == 1 as ::core::ffi::c_int
                                                        {
                                                            existing = 1 as ::core::ffi::c_int;
                                                            break;
                                                        } else {
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                if existing != 1 as ::core::ffi::c_int {
                                                    'port_c_scope_22255: {
                                                        Matrix_Copy23(
                                                            exop,
                                                            3 as ::core::ffi::c_int,
                                                            symop,
                                                            op_count,
                                                        );
                                                        if debug3 == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_22277: {
                                                                printf(
                                                                    b"222found one now is %d\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    op_count + 1 as ::core::ffi::c_int,
                                                                );
                                                                'port_c_scope_22279: {
                                                                    ii = 0 as ::core::ffi::c_int;
                                                                    while ii
                                                                        < 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_22283: {
                                                                            printf(
                                                                                b"%3d%3d%3d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                *(*tmpop1.offset(ii as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                *(*tmpop1.offset(ii as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                                *(*tmpop1.offset(ii as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                                            );
                                                                        }
                                                                        ii += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        op_count += 1;
                                                        if op_count > 48 as ::core::ffi::c_int {
                                                            'port_c_scope_22261: {
                                                                printf(
                                                                    b"222Error!Over 48\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                );
                                                                return 0 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                                n += 1;
                            }
                        }
                        if new2 == op_count {
                            break;
                        }
                        new1 = new2 + 1 as ::core::ffi::c_int;
                        new2 = op_count;
                        i += 1;
                    }
                }
                op_num = op_count;
            }
            k += 1;
        }
    }
    'port_c_scope_22077: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_22125: {
                free(*iden.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*genop.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*exop.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*tmpop.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*tmpop1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(iden as *mut ::core::ffi::c_void);
    free(genop as *mut ::core::ffi::c_void);
    free(exop as *mut ::core::ffi::c_void);
    free(tmpop as *mut ::core::ffi::c_void);
    free(tmpop1 as *mut ::core::ffi::c_void);
    return op_num;
}
#[no_mangle]
pub unsafe extern "C" fn Bravais_Lattice_Symmetry(
    mut bravais_type: ::core::ffi::c_int,
    mut symop: *mut *mut *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut op_num: ::core::ffi::c_int = 0;
    let mut symgen: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut inv: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot3D: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot6Z: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2hex: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Ybc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Zbc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Ybas: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Yfc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Zfc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Tri: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot4Zpri: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Ypri: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot4Zbc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot4Zfc: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut rot2Zpri: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    inv = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21493: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26755: {
                let fresh36 = &raw mut *inv.offset(i as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21494: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26720: {
                'port_c_scope_26721: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26725: {
                            *(*inv.offset(i as isize)).offset(j as isize) = 0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*inv.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot3D = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21499: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26654: {
                let fresh37 = &raw mut *rot3D.offset(i as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21500: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26619: {
                'port_c_scope_26620: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26624: {
                            *(*rot3D.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot3D.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot3D.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot3D.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    rot4Zpri = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21505: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26556: {
                let fresh38 = &raw mut *rot4Zpri.offset(i as isize);
                *fresh38 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21506: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26521: {
                'port_c_scope_26522: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26526: {
                            *(*rot4Zpri.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot4Zpri.offset(0 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    *(*rot4Zpri.offset(1 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot4Zpri.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    rot2hex = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21511: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26457: {
                let fresh39 = &raw mut *rot2hex.offset(i as isize);
                *fresh39 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21512: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26422: {
                'port_c_scope_26423: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26427: {
                            *(*rot2hex.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2hex.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2hex.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2hex.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2hex.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot6Z = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21518: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26347: {
                let fresh40 = &raw mut *rot6Z.offset(i as isize);
                *fresh40 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21519: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26312: {
                'port_c_scope_26313: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26317: {
                            *(*rot6Z.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot6Z.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot6Z.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot6Z.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot6Z.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    rot2Tri = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21525: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26239: {
                let fresh41 = &raw mut *rot2Tri.offset(i as isize);
                *fresh41 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21526: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26204: {
                'port_c_scope_26205: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26209: {
                            *(*rot2Tri.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Tri.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Tri.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Tri.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot2Ypri = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21531: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26138: {
                let fresh42 = &raw mut *rot2Ypri.offset(i as isize);
                *fresh42 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21532: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26103: {
                'port_c_scope_26104: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26108: {
                            *(*rot2Ypri.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Ypri.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot2Ypri.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    *(*rot2Ypri.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    rot4Zbc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21537: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26038: {
                let fresh43 = &raw mut *rot4Zbc.offset(i as isize);
                *fresh43 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21538: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_26003: {
                'port_c_scope_26004: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_26008: {
                            *(*rot4Zbc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot4Zbc.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot4Zbc.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zbc.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zbc.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zbc.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot4Zfc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21545: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25920: {
                let fresh44 = &raw mut *rot4Zfc.offset(i as isize);
                *fresh44 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21546: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25885: {
                'port_c_scope_25886: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25890: {
                            *(*rot4Zfc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot4Zfc.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zfc.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot4Zfc.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zfc.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot4Zfc.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot2Zpri = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21553: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25802: {
                let fresh45 = &raw mut *rot2Zpri.offset(i as isize);
                *fresh45 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21554: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25767: {
                'port_c_scope_25768: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25772: {
                            *(*rot2Zpri.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Zpri.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot2Zpri.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot2Zpri.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    rot2Ybc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21559: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25702: {
                let fresh46 = &raw mut *rot2Ybc.offset(i as isize);
                *fresh46 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21560: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25667: {
                'port_c_scope_25668: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25672: {
                            *(*rot2Ybc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Ybc.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Ybc.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Ybc.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Ybc.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Ybc.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    rot2Zbc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21567: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25583: {
                let fresh47 = &raw mut *rot2Zbc.offset(i as isize);
                *fresh47 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21568: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25548: {
                'port_c_scope_25549: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25553: {
                            *(*rot2Zbc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Zbc.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Zbc.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Zbc.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Zbc.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Zbc.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot2Ybas = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21575: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25464: {
                let fresh48 = &raw mut *rot2Ybas.offset(i as isize);
                *fresh48 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21576: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25429: {
                'port_c_scope_25430: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25434: {
                            *(*rot2Ybas.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Ybas.offset(0 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot2Ybas.offset(1 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    *(*rot2Ybas.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = -(1 as ::core::ffi::c_int);
    rot2Yfc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21581: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25363: {
                let fresh49 = &raw mut *rot2Yfc.offset(i as isize);
                *fresh49 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21582: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25328: {
                'port_c_scope_25329: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25333: {
                            *(*rot2Yfc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Yfc.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Yfc.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Yfc.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Yfc.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Yfc.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    rot2Zfc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_21589: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25244: {
                let fresh50 = &raw mut *rot2Zfc.offset(i as isize);
                *fresh50 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_21590: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_25209: {
                'port_c_scope_25210: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_25214: {
                            *(*rot2Zfc.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    *(*rot2Zfc.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Zfc.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Zfc.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        1 as ::core::ffi::c_int;
    *(*rot2Zfc.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    *(*rot2Zfc.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        -(1 as ::core::ffi::c_int);
    symgen = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(48 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_21597: {
        k = 0 as ::core::ffi::c_int;
        while k < 48 as ::core::ffi::c_int {
            'port_c_scope_25094: {
                let fresh51 = &raw mut *symgen.offset(k as isize);
                *fresh51 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_25096: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_25100: {
                            let fresh52 = &raw mut *(*symgen.offset(k as isize)).offset(i as isize);
                            *fresh52 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_21598: {
        k = 0 as ::core::ffi::c_int;
        while k < 48 as ::core::ffi::c_int {
            'port_c_scope_25026: {
                'port_c_scope_25027: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_25031: {
                            'port_c_scope_25032: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_25036: {
                                        *(*(*symgen.offset(k as isize)).offset(i as isize))
                                            .offset(j as isize) = 0 as ::core::ffi::c_int;
                                        *(*(*symop.offset(k as isize)).offset(i as isize))
                                            .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    Matrix_Copy23(
        inv,
        3 as ::core::ffi::c_int,
        symgen,
        0 as ::core::ffi::c_int,
    );
    match bravais_type {
        1 => {
            Matrix_Copy23(
                rot3D,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot4Zpri,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24906: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24908: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24912: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24914: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24918: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        2 => {
            Matrix_Copy23(
                rot3D,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot4Zbc,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24788: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24790: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24794: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24796: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24800: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        3 => {
            Matrix_Copy23(
                rot3D,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot4Zfc,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24670: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24672: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24676: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24678: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24682: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        4 => {
            Matrix_Copy23(
                rot6Z,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2hex,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24552: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24554: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24558: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24560: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24564: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        5 => {
            Matrix_Copy23(
                rot4Zpri,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Ypri,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24434: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24436: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24440: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24442: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24446: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        6 => {
            Matrix_Copy23(
                rot4Zbc,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Ybc,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24316: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24318: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24322: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24324: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24328: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        7 => {
            Matrix_Copy23(
                rot2Tri,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot3D,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24198: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24200: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24204: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24206: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24210: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        8 => {
            Matrix_Copy23(
                rot2Zpri,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Ypri,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_24080: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_24082: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_24086: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_24088: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_24092: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        9 => {
            Matrix_Copy23(
                rot2Zbc,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Ybc,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23962: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23964: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_23968: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23970: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23974: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        10 => {
            Matrix_Copy23(
                rot2Zfc,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Yfc,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23844: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23846: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_23850: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23852: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23856: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        11 => {
            Matrix_Copy23(
                rot2Zpri,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            Matrix_Copy23(
                rot2Ybas,
                3 as ::core::ffi::c_int,
                symgen,
                2 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23726: {
                    printf(b"3 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23728: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            'port_c_scope_23732: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23734: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23738: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 3 as ::core::ffi::c_int, symop);
        }
        12 => {
            Matrix_Copy23(
                rot2Ypri,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23617: {
                    printf(b"2 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23619: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 2 as ::core::ffi::c_int {
                            'port_c_scope_23623: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23625: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23629: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 2 as ::core::ffi::c_int, symop);
        }
        13 => {
            Matrix_Copy23(
                rot2Ybas,
                3 as ::core::ffi::c_int,
                symgen,
                1 as ::core::ffi::c_int,
            );
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23508: {
                    printf(b"2 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23510: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 2 as ::core::ffi::c_int {
                            'port_c_scope_23514: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23516: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23520: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 2 as ::core::ffi::c_int, symop);
        }
        14 => {
            if debug3 == 1 as ::core::ffi::c_int {
                'port_c_scope_23408: {
                    printf(b"1 generator\n\0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_23410: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 1 as ::core::ffi::c_int {
                            'port_c_scope_23414: {
                                printf(b"%3d\n\0" as *const u8 as *const ::core::ffi::c_char, k);
                                'port_c_scope_23416: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 3 as ::core::ffi::c_int {
                                        'port_c_scope_23420: {
                                            printf(
                                                b"%3d%3d%3d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*symgen.offset(k as isize)).offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            op_num = Symmtry_Operator_Generation(symgen, 1 as ::core::ffi::c_int, symop);
        }
        _ => {
            printf(b"Eorr in lattice type!\n\0" as *const u8 as *const ::core::ffi::c_char);
            return 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_21601: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21789: {
                free(*inv.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot3D.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot6Z.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2hex.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Ybc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Zbc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Ybas.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Yfc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Zfc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Tri.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot4Zpri.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Ypri.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot4Zbc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot4Zfc.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*rot2Zpri.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(inv as *mut ::core::ffi::c_void);
    free(rot3D as *mut ::core::ffi::c_void);
    free(rot6Z as *mut ::core::ffi::c_void);
    free(rot2hex as *mut ::core::ffi::c_void);
    free(rot2Ybc as *mut ::core::ffi::c_void);
    free(rot2Zbc as *mut ::core::ffi::c_void);
    free(rot2Ybas as *mut ::core::ffi::c_void);
    free(rot2Yfc as *mut ::core::ffi::c_void);
    free(rot2Zfc as *mut ::core::ffi::c_void);
    free(rot2Tri as *mut ::core::ffi::c_void);
    free(rot4Zpri as *mut ::core::ffi::c_void);
    free(rot2Ypri as *mut ::core::ffi::c_void);
    free(rot4Zbc as *mut ::core::ffi::c_void);
    free(rot4Zfc as *mut ::core::ffi::c_void);
    free(rot2Zpri as *mut ::core::ffi::c_void);
    'port_c_scope_21617: {
        k = 0 as ::core::ffi::c_int;
        while k < 48 as ::core::ffi::c_int {
            'port_c_scope_21633: {
                'port_c_scope_21634: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_21650: {
                            free(*(*symgen.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*symgen.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(symgen as *mut ::core::ffi::c_void);
    return op_num;
}
#[no_mangle]
pub unsafe extern "C" fn Ascend_Ordering(
    mut xyz_value: *mut ::core::ffi::c_double,
    mut ordering: *mut ::core::ffi::c_int,
    mut tot_atom: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tmp_order: ::core::ffi::c_int = 0;
    let mut tmp_xyz: ::core::ffi::c_double = 0.;
    'port_c_scope_18294: {
        i = 1 as ::core::ffi::c_int;
        while i < tot_atom {
            'port_c_scope_18299: {
                'port_c_scope_18300: {
                    j = i;
                    while j > 0 as ::core::ffi::c_int {
                        'port_c_scope_18304: {
                            if *xyz_value.offset(j as isize)
                                < *xyz_value.offset((j - 1 as ::core::ffi::c_int) as isize)
                            {
                                'port_c_scope_18307: {
                                    tmp_xyz = *xyz_value.offset(j as isize);
                                    *xyz_value.offset(j as isize) =
                                        *xyz_value.offset((j - 1 as ::core::ffi::c_int) as isize);
                                    *xyz_value.offset((j - 1 as ::core::ffi::c_int) as isize) =
                                        tmp_xyz;
                                    tmp_order = *ordering.offset(j as isize);
                                    *ordering.offset(j as isize) =
                                        *ordering.offset((j - 1 as ::core::ffi::c_int) as isize);
                                    *ordering.offset((j - 1 as ::core::ffi::c_int) as isize) =
                                        tmp_order;
                                }
                            }
                        }
                        j -= 1;
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Ordering_Atomic_Position(
    mut atomic_position: *mut *mut ::core::ffi::c_double,
    mut start_atom_indx: ::core::ffi::c_int,
    mut end_atom_indx: ::core::ffi::c_int,
) {
    let mut atom_indx: ::core::ffi::c_int = 0;
    let mut tot_atom: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut num_x: ::core::ffi::c_int = 0;
    let mut num_y: ::core::ffi::c_int = 0;
    let mut start_i: ::core::ffi::c_int = 0;
    let mut ordered_atom_pos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut xyz_value: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_value: ::core::ffi::c_double = 0.;
    let mut ordering: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    tot_atom = end_atom_indx - start_atom_indx;
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_19657: {
            printf(
                b"To be ordered atomic position is:\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_19659: {
                i = 0 as ::core::ffi::c_int;
                while i < tot_atom {
                    'port_c_scope_19663: {
                        atom_indx = i + start_atom_indx;
                        printf(
                            b"atom %2d %12.8f  %12.8f  %12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            atom_indx,
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    ordered_atom_pos = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(tot_atom as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    xyz_value = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(tot_atom as size_t),
    ) as *mut ::core::ffi::c_double;
    ordering = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(tot_atom as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_17901: {
        k = 0 as ::core::ffi::c_int;
        while k < tot_atom {
            'port_c_scope_19583: {
                let fresh35 = &raw mut *ordered_atom_pos.offset(k as isize);
                *fresh35 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                *xyz_value.offset(k as isize) = 0.0f64;
                *ordering.offset(k as isize) = 0 as ::core::ffi::c_int;
            }
            k += 1;
        }
    }
    'port_c_scope_17902: {
        i = 0 as ::core::ffi::c_int;
        while i < tot_atom {
            'port_c_scope_19538: {
                atom_indx = i + start_atom_indx;
                *xyz_value.offset(i as isize) = *(*atomic_position.offset(atom_indx as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
                *ordering.offset(i as isize) = atom_indx;
            }
            i += 1;
        }
    }
    Ascend_Ordering(xyz_value, ordering, tot_atom);
    'port_c_scope_17904: {
        k = 0 as ::core::ffi::c_int;
        while k < tot_atom {
            'port_c_scope_19448: {
                *(*ordered_atom_pos.offset(k as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    *(*atomic_position.offset(*ordering.offset(k as isize) as isize))
                        .offset(0 as ::core::ffi::c_int as isize);
                *(*ordered_atom_pos.offset(k as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    *(*atomic_position.offset(*ordering.offset(k as isize) as isize))
                        .offset(1 as ::core::ffi::c_int as isize);
                *(*ordered_atom_pos.offset(k as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    *(*atomic_position.offset(*ordering.offset(k as isize) as isize))
                        .offset(2 as ::core::ffi::c_int as isize);
            }
            k += 1;
        }
    }
    'port_c_scope_17905: {
        k = 0 as ::core::ffi::c_int;
        while k < tot_atom {
            'port_c_scope_19370: {
                *(*atomic_position.offset((k + start_atom_indx) as isize))
                    .offset(0 as ::core::ffi::c_int as isize) = *(*ordered_atom_pos
                    .offset(k as isize))
                .offset(0 as ::core::ffi::c_int as isize);
                *(*atomic_position.offset((k + start_atom_indx) as isize))
                    .offset(1 as ::core::ffi::c_int as isize) = *(*ordered_atom_pos
                    .offset(k as isize))
                .offset(1 as ::core::ffi::c_int as isize);
                *(*atomic_position.offset((k + start_atom_indx) as isize))
                    .offset(2 as ::core::ffi::c_int as isize) = *(*ordered_atom_pos
                    .offset(k as isize))
                .offset(2 as ::core::ffi::c_int as isize);
            }
            k += 1;
        }
    }
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_19301: {
            printf(b"after ordering x-value:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_19303: {
                i = 0 as ::core::ffi::c_int;
                while i < tot_atom {
                    'port_c_scope_19307: {
                        atom_indx = i + start_atom_indx;
                        printf(
                            b"atom %2d %12.8f  %12.8f  %12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            atom_indx,
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    tmp_value = *(*atomic_position.offset(start_atom_indx as isize))
        .offset(0 as ::core::ffi::c_int as isize);
    num_x = 1 as ::core::ffi::c_int;
    start_i = 0 as ::core::ffi::c_int;
    *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) = *(*atomic_position
        .offset(start_atom_indx as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = start_atom_indx;
    'port_c_scope_17912: {
        i = 1 as ::core::ffi::c_int;
        while i < tot_atom {
            'port_c_scope_18773: {
                atom_indx = i + start_atom_indx;
                if tmp_value
                    == *(*atomic_position.offset(atom_indx as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                {
                    'port_c_scope_18777: {
                        num_x += 1;
                        *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) =
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = atom_indx;
                        if i == tot_atom - 1 as ::core::ffi::c_int {
                            'port_c_scope_19014: {
                                Ascend_Ordering(xyz_value, ordering, num_x);
                                'port_c_scope_19016: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_x {
                                        'port_c_scope_19108: {
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        }
                                        k += 1;
                                    }
                                }
                                'port_c_scope_19017: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_x {
                                        'port_c_scope_19021: {
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize);
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_18778: {
                        Ascend_Ordering(xyz_value, ordering, num_x);
                        'port_c_scope_18780: {
                            k = 0 as ::core::ffi::c_int;
                            while k < num_x {
                                'port_c_scope_18922: {
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                }
                                k += 1;
                            }
                        }
                        'port_c_scope_18781: {
                            k = 0 as ::core::ffi::c_int;
                            while k < num_x {
                                'port_c_scope_18835: {
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(0 as ::core::ffi::c_int as isize);
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                }
                                k += 1;
                            }
                        }
                        start_i = i;
                        num_x = 1 as ::core::ffi::c_int;
                        tmp_value = *(*atomic_position.offset(atom_indx as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) =
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = atom_indx;
                    }
                }
            }
            i += 1;
        }
    }
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_18705: {
            printf(b"after ordering x,y-value:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_18707: {
                i = 0 as ::core::ffi::c_int;
                while i < tot_atom {
                    'port_c_scope_18711: {
                        atom_indx = i + start_atom_indx;
                        printf(
                            b"atom %2d %12.8f  %12.8f  %12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            atom_indx,
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    tmp_value = *(*atomic_position.offset(start_atom_indx as isize))
        .offset(1 as ::core::ffi::c_int as isize);
    num_x = 1 as ::core::ffi::c_int;
    start_i = 0 as ::core::ffi::c_int;
    *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) = *(*atomic_position
        .offset(start_atom_indx as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = start_atom_indx;
    'port_c_scope_17919: {
        i = 1 as ::core::ffi::c_int;
        while i < tot_atom {
            'port_c_scope_18045: {
                atom_indx = i + start_atom_indx;
                if tmp_value
                    == *(*atomic_position.offset(atom_indx as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                {
                    'port_c_scope_18049: {
                        num_x += 1;
                        *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) =
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                        *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = atom_indx;
                        if i == tot_atom - 1 as ::core::ffi::c_int {
                            'port_c_scope_18418: {
                                Ascend_Ordering(xyz_value, ordering, num_x);
                                'port_c_scope_18420: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_x {
                                        'port_c_scope_18512: {
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(0 as ::core::ffi::c_int as isize);
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            *(*ordered_atom_pos.offset(k as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*atomic_position
                                                    .offset(*ordering.offset(k as isize) as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        }
                                        k += 1;
                                    }
                                }
                                'port_c_scope_18421: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num_x {
                                        'port_c_scope_18425: {
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(0 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize);
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                            *(*atomic_position.offset(
                                                (start_i + k + start_atom_indx) as isize,
                                            ))
                                            .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*ordered_atom_pos.offset(k as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                        }
                                        k += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_18050: {
                        Ascend_Ordering(xyz_value, ordering, num_x);
                        'port_c_scope_18052: {
                            k = 0 as ::core::ffi::c_int;
                            while k < num_x {
                                'port_c_scope_18197: {
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize);
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    *(*ordered_atom_pos.offset(k as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) =
                                        *(*atomic_position
                                            .offset(*ordering.offset(k as isize) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                }
                                k += 1;
                            }
                        }
                        'port_c_scope_18053: {
                            k = 0 as ::core::ffi::c_int;
                            while k < num_x {
                                'port_c_scope_18110: {
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(0 as ::core::ffi::c_int as isize);
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                    *(*atomic_position
                                        .offset((start_i + k + start_atom_indx) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                        *(*ordered_atom_pos.offset(k as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                }
                                k += 1;
                            }
                        }
                        start_i = i;
                        num_x = 1 as ::core::ffi::c_int;
                        tmp_value = *(*atomic_position.offset(atom_indx as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        *xyz_value.offset((num_x - 1 as ::core::ffi::c_int) as isize) =
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                        *ordering.offset((num_x - 1 as ::core::ffi::c_int) as isize) = atom_indx;
                    }
                }
            }
            i += 1;
        }
    }
    if debug2 == 1 as ::core::ffi::c_int {
        'port_c_scope_17973: {
            printf(b"after ordering x,y,z-value:\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_17975: {
                i = 0 as ::core::ffi::c_int;
                while i < tot_atom {
                    'port_c_scope_17979: {
                        atom_indx = i + start_atom_indx;
                        printf(
                            b"atom %2d %12.8f  %12.8f  %12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            atom_indx,
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*atomic_position.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    'port_c_scope_17921: {
        k = 0 as ::core::ffi::c_int;
        while k < tot_atom {
            'port_c_scope_17950: {
                free(*ordered_atom_pos.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(ordered_atom_pos as *mut ::core::ffi::c_void);
    free(xyz_value as *mut ::core::ffi::c_void);
    free(ordering as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Chk_Pure_Point_Group_Op(
    mut exop: *mut *mut ::core::ffi::c_int,
    mut atomic_position: *mut *mut ::core::ffi::c_double,
    mut atom_species: *mut ::core::ffi::c_int,
    mut atom_num: ::core::ffi::c_int,
    mut atom_type: ::core::ffi::c_int,
    mut trans_vec: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut atom_indx: ::core::ffi::c_int = 0;
    let mut atom_type_indx: ::core::ffi::c_int = 0;
    let mut start_atom_indx: ::core::ffi::c_int = 0;
    let mut end_atom_indx: ::core::ffi::c_int = 0;
    let mut atom_indx2: ::core::ffi::c_int = 0;
    let mut pure_point: ::core::ffi::c_int = 0;
    let mut foundone: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut roted_xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut markone: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut diff_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: ::core::ffi::c_char = 0;
    let mut smallest_species: ::core::ffi::c_int = 0;
    foundone = 0 as ::core::ffi::c_int;
    roted_xyz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(atom_num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    markone = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    diff_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_17201: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num {
            'port_c_scope_21026: {
                let fresh34 = &raw mut *roted_xyz.offset(k as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_21028: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_21032: {
                            *(*roted_xyz.offset(k as isize)).offset(i as isize) = 0.0f64;
                            *tmp_vec.offset(i as isize) = 3.0f64;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    j = *atom_species.offset(0 as ::core::ffi::c_int as isize);
    smallest_species = 0 as ::core::ffi::c_int;
    'port_c_scope_17204: {
        i = 1 as ::core::ffi::c_int;
        while i < atom_type {
            'port_c_scope_20959: {
                if *atom_species.offset(i as isize)
                    - *atom_species.offset((i - 1 as ::core::ffi::c_int) as isize)
                    < j
                {
                    'port_c_scope_20962: {
                        j = *atom_species.offset(i as isize)
                            - *atom_species.offset((i - 1 as ::core::ffi::c_int) as isize);
                        smallest_species = i;
                    }
                }
            }
            i += 1;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_20945: {
            printf(
                b"smallest number of species is %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                smallest_species,
            );
        }
    }
    'port_c_scope_17206: {
        atom_type_indx = 0 as ::core::ffi::c_int;
        while atom_type_indx < atom_type {
            'port_c_scope_20353: {
                if atom_type_indx == 0 as ::core::ffi::c_int {
                    'port_c_scope_20916: {
                        start_atom_indx = 0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_20917: {
                        start_atom_indx = *atom_species
                            .offset((atom_type_indx - 1 as ::core::ffi::c_int) as isize);
                    }
                }
                end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                'port_c_scope_20356: {
                    atom_indx = start_atom_indx;
                    while atom_indx < end_atom_indx {
                        'port_c_scope_20755: {
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_20887: {
                                    printf(
                                        b"atom %3d \0" as *const u8 as *const ::core::ffi::c_char,
                                        atom_indx,
                                    );
                                }
                            }
                            'port_c_scope_20757: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_20772: {
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20860: {
                                                printf(
                                                    b"%12.8f-->\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*atomic_position.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                        *(*atomic_position.offset(atom_indx as isize))
                                            .offset(i as isize) = *(*atomic_position
                                            .offset(atom_indx as isize))
                                        .offset(i as isize)
                                            - floor(
                                                *(*atomic_position.offset(atom_indx as isize))
                                                    .offset(i as isize),
                                            );
                                        *(*atomic_position.offset(atom_indx as isize))
                                            .offset(i as isize) = fmod(
                                            *(*atomic_position.offset(atom_indx as isize))
                                                .offset(i as isize)
                                                + 1000.5f64,
                                            1.0f64,
                                        ) - 0.5f64;
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20778: {
                                                printf(
                                                    b"%10.8f\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*atomic_position.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_20760: {
                                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                }
                            }
                        }
                        atom_indx += 1;
                    }
                }
                Ordering_Atomic_Position(atomic_position, start_atom_indx, end_atom_indx);
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_20733: {
                        printf(
                            b"NOW applying Symmetry Operation:\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
                'port_c_scope_20359: {
                    atom_indx = start_atom_indx;
                    while atom_indx < end_atom_indx {
                        'port_c_scope_20373: {
                            *(*roted_xyz.offset(atom_indx as isize))
                                .offset(0 as ::core::ffi::c_int as isize) = *(*exop
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *(*atomic_position.offset(atom_indx as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                            *(*roted_xyz.offset(atom_indx as isize))
                                .offset(1 as ::core::ffi::c_int as isize) = *(*exop
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *(*atomic_position.offset(atom_indx as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                            *(*roted_xyz.offset(atom_indx as isize))
                                .offset(2 as ::core::ffi::c_int as isize) = *(*exop
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *(*atomic_position.offset(atom_indx as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                + *(*exop.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *(*atomic_position.offset(atom_indx as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_20508: {
                                    printf(
                                        b"atom %3d \0" as *const u8 as *const ::core::ffi::c_char,
                                        atom_indx,
                                    );
                                }
                            }
                            'port_c_scope_20378: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_20393: {
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20481: {
                                                printf(
                                                    b"%12.8f-->\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*atomic_position.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                        *(*roted_xyz.offset(atom_indx as isize))
                                            .offset(i as isize) = *(*roted_xyz
                                            .offset(atom_indx as isize))
                                        .offset(i as isize)
                                            - floor(
                                                *(*roted_xyz.offset(atom_indx as isize))
                                                    .offset(i as isize),
                                            );
                                        *(*roted_xyz.offset(atom_indx as isize))
                                            .offset(i as isize) = fmod(
                                            *(*roted_xyz.offset(atom_indx as isize))
                                                .offset(i as isize)
                                                + 1000.5f64,
                                            1.0f64,
                                        ) - 0.5f64;
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_20399: {
                                                printf(
                                                    b"%10.8f\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*roted_xyz.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_20381: {
                                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                }
                            }
                        }
                        atom_indx += 1;
                    }
                }
                Ordering_Atomic_Position(roted_xyz, start_atom_indx, end_atom_indx);
            }
            atom_type_indx += 1;
        }
    }
    if smallest_species == 0 as ::core::ffi::c_int {
        'port_c_scope_20330: {
            start_atom_indx = 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_20331: {
            start_atom_indx =
                *atom_species.offset((smallest_species - 1 as ::core::ffi::c_int) as isize);
        }
    }
    *markone.offset(0 as ::core::ffi::c_int as isize) =
        *(*roted_xyz.offset(start_atom_indx as isize)).offset(0 as ::core::ffi::c_int as isize);
    *markone.offset(1 as ::core::ffi::c_int as isize) =
        *(*roted_xyz.offset(start_atom_indx as isize)).offset(1 as ::core::ffi::c_int as isize);
    *markone.offset(2 as ::core::ffi::c_int as isize) =
        *(*roted_xyz.offset(start_atom_indx as isize)).offset(2 as ::core::ffi::c_int as isize);
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_20263: {
            printf(
                b"MARKED atom is %12.8f%12.8f%12.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *markone.offset(0 as ::core::ffi::c_int as isize),
                *markone.offset(1 as ::core::ffi::c_int as isize),
                *markone.offset(2 as ::core::ffi::c_int as isize),
            );
        }
    }
    'port_c_scope_17212: {
        atom_indx = start_atom_indx;
        while atom_indx < *atom_species.offset(smallest_species as isize) {
            'port_c_scope_17316: {
                *trans_vec.offset(0 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    - *markone.offset(0 as ::core::ffi::c_int as isize);
                *trans_vec.offset(1 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    - *markone.offset(1 as ::core::ffi::c_int as isize);
                *trans_vec.offset(2 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                    - *markone.offset(2 as ::core::ffi::c_int as isize);
                *trans_vec.offset(0 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(0 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                *trans_vec.offset(1 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(1 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                *trans_vec.offset(2 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(2 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                if fabs(*trans_vec.offset(0 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_20120: {
                        *trans_vec.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if fabs(*trans_vec.offset(1 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_20099: {
                        *trans_vec.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if fabs(*trans_vec.offset(2 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_20078: {
                        *trans_vec.offset(2 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_20021: {
                        printf(
                            b"atom %2d and \0" as *const u8 as *const ::core::ffi::c_char,
                            atom_indx,
                        );
                        printf(
                            b"TRANS_VEC %12.8f%12.8f%12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *trans_vec.offset(0 as ::core::ffi::c_int as isize),
                            *trans_vec.offset(1 as ::core::ffi::c_int as isize),
                            *trans_vec.offset(2 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"tmp_vec %12.8f%12.8f%12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *tmp_vec.offset(0 as ::core::ffi::c_int as isize),
                            *tmp_vec.offset(1 as ::core::ffi::c_int as isize),
                            *tmp_vec.offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                }
                if *trans_vec.offset(0 as ::core::ffi::c_int as isize)
                    > CGlobals::smallvalue + *tmp_vec.offset(0 as ::core::ffi::c_int as isize)
                    || *trans_vec.offset(1 as ::core::ffi::c_int as isize)
                        > CGlobals::smallvalue + *tmp_vec.offset(1 as ::core::ffi::c_int as isize)
                    || *trans_vec.offset(2 as ::core::ffi::c_int as isize)
                        > CGlobals::smallvalue + *tmp_vec.offset(2 as ::core::ffi::c_int as isize)
                {
                    'port_c_scope_17329: {
                        if debug3 == 1 as ::core::ffi::c_int {
                            'port_c_scope_19965: {
                                printf(
                                    b"Ignore too large vector\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                } else {
                    'port_c_scope_17330: {
                        if debug3 == 1 as ::core::ffi::c_int {
                            'port_c_scope_19954: {
                                printf(
                                    b"applying TRANSLATION vectors:\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                        }
                        'port_c_scope_17332: {
                            atom_type_indx = 0 as ::core::ffi::c_int;
                            while atom_type_indx < atom_type {
                                'port_c_scope_17868: {
                                    if atom_type_indx == 0 as ::core::ffi::c_int {
                                        'port_c_scope_19925: {
                                            start_atom_indx = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_19926: {
                                            start_atom_indx = *atom_species.offset(
                                                (atom_type_indx - 1 as ::core::ffi::c_int) as isize,
                                            );
                                        }
                                    }
                                    end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                                    'port_c_scope_17871: {
                                        atom_indx2 = start_atom_indx;
                                        while atom_indx2 < end_atom_indx {
                                            'port_c_scope_19735: {
                                                if debug3 == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_19896: {
                                                        printf(
                                                            b"atom %3d \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            atom_indx2,
                                                        );
                                                    }
                                                }
                                                'port_c_scope_19737: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_19752: {
                                                            if debug3 == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_19868: {
                                                                    printf(
                                                                        b"%12.8f-->\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*roted_xyz.offset(atom_indx2 as isize)).offset(i as isize),
                                                                    );
                                                                }
                                                            }
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize)
                                                                + *trans_vec.offset(i as isize);
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize)
                                                                - floor(
                                                                    *(*roted_xyz.offset(
                                                                        atom_indx2 as isize,
                                                                    ))
                                                                    .offset(i as isize),
                                                                );
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = fmod(
                                                                *(*roted_xyz
                                                                    .offset(atom_indx2 as isize))
                                                                .offset(i as isize)
                                                                    + 1000.5f64,
                                                                1.0f64,
                                                            ) - 0.5f64;
                                                            if debug3 == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_19759: {
                                                                    printf(
                                                                        b"%10.8f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *(*roted_xyz.offset(atom_indx2 as isize)).offset(i as isize),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                if debug3 == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_19740: {
                                                        printf(
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                            atom_indx2 += 1;
                                        }
                                    }
                                    Ordering_Atomic_Position(
                                        roted_xyz,
                                        start_atom_indx,
                                        end_atom_indx,
                                    );
                                }
                                atom_type_indx += 1;
                            }
                        }
                        pure_point = 0 as ::core::ffi::c_int;
                        'port_c_scope_17334: {
                            atom_type_indx = 0 as ::core::ffi::c_int;
                            while atom_type_indx < atom_type {
                                if atom_type_indx == 0 as ::core::ffi::c_int {
                                    'port_c_scope_17834: {
                                        start_atom_indx = 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_17835: {
                                        start_atom_indx = *atom_species.offset(
                                            (atom_type_indx - 1 as ::core::ffi::c_int) as isize,
                                        );
                                    }
                                }
                                end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                                'port_c_scope_17552: {
                                    atom_indx2 = start_atom_indx;
                                    while atom_indx2 < end_atom_indx {
                                        *diff_vec.offset(0 as ::core::ffi::c_int as isize) =
                                            *(*atomic_position.offset(atom_indx2 as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                - *(*roted_xyz.offset(atom_indx2 as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize);
                                        *diff_vec.offset(1 as ::core::ffi::c_int as isize) =
                                            *(*atomic_position.offset(atom_indx2 as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                - *(*roted_xyz.offset(atom_indx2 as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                        *diff_vec.offset(2 as ::core::ffi::c_int as isize) =
                                            *(*atomic_position.offset(atom_indx2 as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                - *(*roted_xyz.offset(atom_indx2 as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                        *diff_vec.offset(0 as ::core::ffi::c_int as isize) = fmod(
                                            *diff_vec.offset(0 as ::core::ffi::c_int as isize)
                                                + 1000.0f64,
                                            1.0f64,
                                        );
                                        *diff_vec.offset(1 as ::core::ffi::c_int as isize) = fmod(
                                            *diff_vec.offset(1 as ::core::ffi::c_int as isize)
                                                + 1000.0f64,
                                            1.0f64,
                                        );
                                        *diff_vec.offset(2 as ::core::ffi::c_int as isize) = fmod(
                                            *diff_vec.offset(2 as ::core::ffi::c_int as isize)
                                                + 1000.0f64,
                                            1.0f64,
                                        );
                                        if fabs(
                                            *diff_vec.offset(0 as ::core::ffi::c_int as isize)
                                                - 1.0f64,
                                        ) < CGlobals::smallvalue
                                        {
                                            'port_c_scope_17676: {
                                                *diff_vec
                                                    .offset(0 as ::core::ffi::c_int as isize) =
                                                    0.0f64;
                                            }
                                        }
                                        if fabs(
                                            *diff_vec.offset(1 as ::core::ffi::c_int as isize)
                                                - 1.0f64,
                                        ) < CGlobals::smallvalue
                                        {
                                            'port_c_scope_17655: {
                                                *diff_vec
                                                    .offset(1 as ::core::ffi::c_int as isize) =
                                                    0.0f64;
                                            }
                                        }
                                        if fabs(
                                            *diff_vec.offset(2 as ::core::ffi::c_int as isize)
                                                - 1.0f64,
                                        ) < CGlobals::smallvalue
                                        {
                                            'port_c_scope_17634: {
                                                *diff_vec
                                                    .offset(2 as ::core::ffi::c_int as isize) =
                                                    0.0f64;
                                            }
                                        }
                                        if fabs(*diff_vec.offset(0 as ::core::ffi::c_int as isize))
                                            < CGlobals::smallvalue
                                            && fabs(
                                                *diff_vec.offset(1 as ::core::ffi::c_int as isize),
                                            ) < CGlobals::smallvalue
                                            && fabs(
                                                *diff_vec.offset(2 as ::core::ffi::c_int as isize),
                                            ) < CGlobals::smallvalue
                                        {
                                            'port_c_scope_17575: {
                                                pure_point = 1 as ::core::ffi::c_int;
                                            }
                                            atom_indx2 += 1;
                                        } else {
                                            pure_point = 0 as ::core::ffi::c_int;
                                            if debug3 == 1 as ::core::ffi::c_int {
                                                'port_c_scope_17581: {
                                                    printf(
                                                        b"NOT TRANSLATED!!!!!\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                            break;
                                        }
                                    }
                                }
                                if pure_point == 0 as ::core::ffi::c_int {
                                    break;
                                }
                                atom_type_indx += 1;
                            }
                        }
                        if pure_point == 1 as ::core::ffi::c_int {
                            'port_c_scope_17504: {
                                *tmp_vec.offset(0 as ::core::ffi::c_int as isize) =
                                    *trans_vec.offset(0 as ::core::ffi::c_int as isize);
                                *tmp_vec.offset(1 as ::core::ffi::c_int as isize) =
                                    *trans_vec.offset(1 as ::core::ffi::c_int as isize);
                                *tmp_vec.offset(2 as ::core::ffi::c_int as isize) =
                                    *trans_vec.offset(2 as ::core::ffi::c_int as isize);
                                foundone = 1 as ::core::ffi::c_int;
                            }
                        }
                        'port_c_scope_17336: {
                            atom_type_indx = 0 as ::core::ffi::c_int;
                            while atom_type_indx < atom_type {
                                'port_c_scope_17340: {
                                    if atom_type_indx == 0 as ::core::ffi::c_int {
                                        'port_c_scope_17475: {
                                            start_atom_indx = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_17476: {
                                            start_atom_indx = *atom_species.offset(
                                                (atom_type_indx - 1 as ::core::ffi::c_int) as isize,
                                            );
                                        }
                                    }
                                    end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                                    'port_c_scope_17343: {
                                        atom_indx2 = start_atom_indx;
                                        while atom_indx2 < end_atom_indx {
                                            'port_c_scope_17347: {
                                                'port_c_scope_17348: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_17352: {
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize)
                                                                - *trans_vec.offset(i as isize);
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize)
                                                                - floor(
                                                                    *(*roted_xyz.offset(
                                                                        atom_indx2 as isize,
                                                                    ))
                                                                    .offset(i as isize),
                                                                );
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize) = fmod(
                                                                *(*roted_xyz
                                                                    .offset(atom_indx2 as isize))
                                                                .offset(i as isize)
                                                                    + 1000.5f64,
                                                                1.0f64,
                                                            ) - 0.5f64;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            atom_indx2 += 1;
                                        }
                                    }
                                }
                                atom_type_indx += 1;
                            }
                        }
                    }
                }
            }
            atom_indx += 1;
        }
    }
    if foundone == 1 as ::core::ffi::c_int {
        'port_c_scope_17276: {
            *trans_vec.offset(0 as ::core::ffi::c_int as isize) =
                *tmp_vec.offset(0 as ::core::ffi::c_int as isize);
            *trans_vec.offset(1 as ::core::ffi::c_int as isize) =
                *tmp_vec.offset(1 as ::core::ffi::c_int as isize);
            *trans_vec.offset(2 as ::core::ffi::c_int as isize) =
                *tmp_vec.offset(2 as ::core::ffi::c_int as isize);
        }
    }
    'port_c_scope_17214: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num {
            'port_c_scope_17254: {
                free(*roted_xyz.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(roted_xyz as *mut ::core::ffi::c_void);
    free(markone as *mut ::core::ffi::c_void);
    free(tmp_vec as *mut ::core::ffi::c_void);
    free(diff_vec as *mut ::core::ffi::c_void);
    return foundone;
}
#[no_mangle]
pub unsafe extern "C" fn Get_Symmetry_Operation(
    mut symop: *mut *mut *mut ::core::ffi::c_int,
    mut opnum: *mut ::core::ffi::c_int,
    mut atomic_position: *mut *mut ::core::ffi::c_double,
    mut atom_species: *mut ::core::ffi::c_int,
    mut atom_num: ::core::ffi::c_int,
    mut atom_type: ::core::ffi::c_int,
    mut num_pnt_op: *mut ::core::ffi::c_int,
    mut trans_op_vec: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut pure_point: ::core::ffi::c_int = 0;
    let mut exop: *mut *mut ::core::ffi::c_int = ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut spg_op: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut trans_vec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: ::core::ffi::c_char = 0;
    let mut op_num: ::core::ffi::c_int = 0;
    let mut sizeof_matrix: ::core::ffi::c_int = 0;
    let mut num_pure_pnt_op: ::core::ffi::c_int = 0;
    let mut num_spg_op: ::core::ffi::c_int = 0;
    num_pure_pnt_op = 0 as ::core::ffi::c_int;
    num_spg_op = 0 as ::core::ffi::c_int;
    pure_point = 0 as ::core::ffi::c_int;
    op_num = *opnum;
    sizeof_matrix = op_num;
    spg_op = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(op_num as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_16580: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            'port_c_scope_21357: {
                let fresh30 = &raw mut *spg_op.offset(k as isize);
                *fresh30 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_21359: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_21363: {
                            let fresh31 = &raw mut *(*spg_op.offset(k as isize)).offset(i as isize);
                            *fresh31 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_21365: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    *(*(*spg_op.offset(k as isize)).offset(i as isize))
                                        .offset(j as isize) = 0 as ::core::ffi::c_int;
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    trans_vec = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(op_num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16582: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            'port_c_scope_21296: {
                let fresh32 = &raw mut *trans_vec.offset(k as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_21298: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        *(*trans_vec.offset(k as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    exop = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    tmp_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_16585: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21242: {
                let fresh33 = &raw mut *exop.offset(i as isize);
                *fresh33 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                *tmp_vec.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_16586: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21207: {
                'port_c_scope_21208: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_21212: {
                            *(*exop.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_16587: {
        k = 0 as ::core::ffi::c_int;
        while k < op_num {
            'port_c_scope_16950: {
                Matrix_Copy32(exop, 3 as ::core::ffi::c_int, symop, k);
                if debug2 == 1 as ::core::ffi::c_int {
                    'port_c_scope_21128: {
                        printf(
                            b"operation %2d:\n\0" as *const u8 as *const ::core::ffi::c_char,
                            k,
                        );
                        'port_c_scope_21130: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 3 as ::core::ffi::c_int {
                                'port_c_scope_21134: {
                                    printf(
                                        b"%4d%4d%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*exop.offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                        *(*exop.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*exop.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                }
                pure_point = Chk_Pure_Point_Group_Op(
                    exop,
                    atomic_position,
                    atom_species,
                    atom_num,
                    atom_type,
                    tmp_vec,
                );
                if pure_point == 1 as ::core::ffi::c_int {
                    'port_c_scope_16956: {
                        if debug2 == 1 as ::core::ffi::c_int {
                            'port_c_scope_17145: {
                                printf(
                                    b"********************This is an allowed symmetry. Number %2d\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    k,
                                );
                            }
                        }
                        if fabs(*tmp_vec.offset(0 as ::core::ffi::c_int as isize))
                            < CGlobals::smallvalue
                            && fabs(*tmp_vec.offset(1 as ::core::ffi::c_int as isize))
                                < CGlobals::smallvalue
                            && fabs(*tmp_vec.offset(2 as ::core::ffi::c_int as isize))
                                < CGlobals::smallvalue
                        {
                            'port_c_scope_16975: {
                                Matrix_Copy23(
                                    exop,
                                    3 as ::core::ffi::c_int,
                                    symop,
                                    num_pure_pnt_op,
                                );
                                *(*trans_op_vec.offset(num_pure_pnt_op as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                                *(*trans_op_vec.offset(num_pure_pnt_op as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                                *(*trans_op_vec.offset(num_pure_pnt_op as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = 0.0f64;
                                num_pure_pnt_op += 1;
                            }
                        } else {
                            'port_c_scope_16976: {
                                Matrix_Copy23(exop, 3 as ::core::ffi::c_int, spg_op, num_spg_op);
                                *(*trans_vec.offset(num_spg_op as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    *tmp_vec.offset(0 as ::core::ffi::c_int as isize);
                                *(*trans_vec.offset(num_spg_op as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    *tmp_vec.offset(1 as ::core::ffi::c_int as isize);
                                *(*trans_vec.offset(num_spg_op as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    *tmp_vec.offset(2 as ::core::ffi::c_int as isize);
                                if debug2 == 1 as ::core::ffi::c_int {
                                    'port_c_scope_16986: {
                                        printf(
                                            b"********************But with translation vector%8.5f%8.5f%8.5f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            *tmp_vec.offset(0 as ::core::ffi::c_int as isize),
                                            *tmp_vec.offset(1 as ::core::ffi::c_int as isize),
                                            *tmp_vec.offset(2 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                                num_spg_op += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_16957: {
                        if debug2 == 1 as ::core::ffi::c_int {
                            'port_c_scope_16960: {
                                printf(
                                    b"!!!NOT allowed symmetry. Number %2d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    k,
                                );
                            }
                        }
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_16588: {
        i = 0 as ::core::ffi::c_int;
        while i < num_spg_op {
            'port_c_scope_16847: {
                Matrix_Copy32(exop, 3 as ::core::ffi::c_int, spg_op, i);
                Matrix_Copy23(exop, 3 as ::core::ffi::c_int, symop, i + num_pure_pnt_op);
                *(*trans_op_vec.offset((i + num_pure_pnt_op) as isize))
                    .offset(0 as ::core::ffi::c_int as isize) =
                    *(*trans_vec.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize);
                *(*trans_op_vec.offset((i + num_pure_pnt_op) as isize))
                    .offset(1 as ::core::ffi::c_int as isize) =
                    *(*trans_vec.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize);
                *(*trans_op_vec.offset((i + num_pure_pnt_op) as isize))
                    .offset(2 as ::core::ffi::c_int as isize) =
                    *(*trans_vec.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize);
            }
            i += 1;
        }
    }
    op_num = num_pure_pnt_op + num_spg_op;
    'port_c_scope_16590: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16803: {
                'port_c_scope_16804: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_16808: {
                            *(*exop.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_16591: {
        i = op_num;
        while i < *opnum {
            'port_c_scope_16744: {
                Matrix_Copy23(exop, 3 as ::core::ffi::c_int, symop, i);
                *(*trans_op_vec.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*trans_op_vec.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    0.0f64;
                *(*trans_op_vec.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    0.0f64;
            }
            i += 1;
        }
    }
    *opnum = op_num;
    *num_pnt_op = num_pure_pnt_op;
    'port_c_scope_16594: {
        k = 0 as ::core::ffi::c_int;
        while k < sizeof_matrix {
            'port_c_scope_16707: {
                free(*trans_vec.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(trans_vec as *mut ::core::ffi::c_void);
    'port_c_scope_16596: {
        k = 0 as ::core::ffi::c_int;
        while k < sizeof_matrix {
            'port_c_scope_16648: {
                'port_c_scope_16649: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_16665: {
                            free(*(*spg_op.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*spg_op.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(spg_op as *mut ::core::ffi::c_void);
    'port_c_scope_16598: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_16618: {
                free(*exop.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_vec as *mut ::core::ffi::c_void);
    free(exop as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Chk_Primitive_Cell(
    mut bravais_type: ::core::ffi::c_int,
    mut cell_parameters: *mut ::core::ffi::c_double,
    mut lattice_vector: *mut *mut ::core::ffi::c_double,
    mut atomic_position: *mut *mut ::core::ffi::c_double,
    mut atom_species: *mut ::core::ffi::c_int,
    mut atom_num: ::core::ffi::c_int,
    mut atom_type: ::core::ffi::c_int,
    mut platt: *mut *mut ::core::ffi::c_double,
    mut ptran_vec: *mut *mut ::core::ffi::c_double,
    mut pcell_parameters: *mut ::core::ffi::c_double,
    mut npcell: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut atom_indx: ::core::ffi::c_int = 0;
    let mut atom_type_indx: ::core::ffi::c_int = 0;
    let mut start_atom_indx: ::core::ffi::c_int = 0;
    let mut end_atom_indx: ::core::ffi::c_int = 0;
    let mut atom_indx2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut jp: ::core::ffi::c_int = 0;
    let mut kp: ::core::ffi::c_int = 0;
    let mut roted_xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut markone: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut diff_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut trans_vec: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: ::core::ffi::c_char = 0;
    let mut smallest_species: ::core::ffi::c_int = 0;
    let mut pure_point: ::core::ffi::c_int = 0;
    let mut ptrans_num: ::core::ffi::c_int = 0;
    let mut pcell_brav: ::core::ffi::c_int = 0;
    let mut cellvol: ::core::ffi::c_double = 0.;
    let mut pcellvol: ::core::ffi::c_double = 0.;
    roted_xyz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(atom_num as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    markone = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    diff_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    trans_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_38335: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num {
            'port_c_scope_40914: {
                let fresh63 = &raw mut *roted_xyz.offset(k as isize);
                *fresh63 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_40916: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 3 as ::core::ffi::c_int {
                        'port_c_scope_40920: {
                            *(*roted_xyz.offset(k as isize)).offset(i as isize) = 0.0f64;
                            *(*ptran_vec.offset(k as isize)).offset(i as isize) = 0.0f64;
                            *tmp_vec.offset(i as isize) = 3.0f64;
                            *trans_vec.offset(i as isize) = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_38336: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_40877: {
                *(*ptran_vec.offset(atom_num as isize)).offset(i as isize) = 0.0f64;
                *(*ptran_vec.offset((atom_num + 1 as ::core::ffi::c_int) as isize))
                    .offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    j = *atom_species.offset(0 as ::core::ffi::c_int as isize);
    smallest_species = 0 as ::core::ffi::c_int;
    'port_c_scope_38339: {
        i = 1 as ::core::ffi::c_int;
        while i < atom_type {
            'port_c_scope_40811: {
                if *atom_species.offset(i as isize)
                    - *atom_species.offset((i - 1 as ::core::ffi::c_int) as isize)
                    < j
                {
                    'port_c_scope_40814: {
                        j = *atom_species.offset(i as isize)
                            - *atom_species.offset((i - 1 as ::core::ffi::c_int) as isize);
                        smallest_species = i;
                    }
                }
            }
            i += 1;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_40797: {
            printf(
                b"smallest number of species is %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                smallest_species,
            );
        }
    }
    if smallest_species == 0 as ::core::ffi::c_int {
        'port_c_scope_40776: {
            start_atom_indx = 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_40777: {
            start_atom_indx =
                *atom_species.offset((smallest_species - 1 as ::core::ffi::c_int) as isize);
        }
    }
    if *atom_species.offset(smallest_species as isize) - start_atom_indx == 1 as ::core::ffi::c_int
    {
        'port_c_scope_40619: {
            printf(
                b"Original cell was already a primitive cell.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            *npcell = 1 as ::core::ffi::c_int;
            'port_c_scope_40622: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_40713: {
                        'port_c_scope_40714: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_40718: {
                                    *(*platt.offset(i as isize)).offset(j as isize) =
                                        *(*lattice_vector.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_40623: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_40689: {
                        *pcell_parameters.offset(i as isize) = *cell_parameters.offset(i as isize);
                    }
                    i += 1;
                }
            }
            'port_c_scope_40624: {
                k = 0 as ::core::ffi::c_int;
                while k < atom_num {
                    'port_c_scope_40666: {
                        free(*roted_xyz.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(roted_xyz as *mut ::core::ffi::c_void);
            free(markone as *mut ::core::ffi::c_void);
            free(tmp_vec as *mut ::core::ffi::c_void);
            free(diff_vec as *mut ::core::ffi::c_void);
            free(trans_vec as *mut ::core::ffi::c_void);
            return bravais_type;
        }
    }
    'port_c_scope_38343: {
        atom_type_indx = 0 as ::core::ffi::c_int;
        while atom_type_indx < atom_type {
            'port_c_scope_40412: {
                if atom_type_indx == 0 as ::core::ffi::c_int {
                    'port_c_scope_40590: {
                        start_atom_indx = 0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_40591: {
                        start_atom_indx = *atom_species
                            .offset((atom_type_indx - 1 as ::core::ffi::c_int) as isize);
                    }
                }
                end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                'port_c_scope_40415: {
                    atom_indx = start_atom_indx;
                    while atom_indx < end_atom_indx {
                        'port_c_scope_40429: {
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_40561: {
                                    printf(
                                        b"atom %3d \0" as *const u8 as *const ::core::ffi::c_char,
                                        atom_indx,
                                    );
                                }
                            }
                            'port_c_scope_40431: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_40446: {
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_40534: {
                                                printf(
                                                    b"%12.8f-->\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*atomic_position.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                        *(*atomic_position.offset(atom_indx as isize))
                                            .offset(i as isize) = *(*atomic_position
                                            .offset(atom_indx as isize))
                                        .offset(i as isize)
                                            - floor(
                                                *(*atomic_position.offset(atom_indx as isize))
                                                    .offset(i as isize),
                                            );
                                        *(*atomic_position.offset(atom_indx as isize))
                                            .offset(i as isize) = fmod(
                                            *(*atomic_position.offset(atom_indx as isize))
                                                .offset(i as isize)
                                                + 1000.5f64,
                                            1.0f64,
                                        ) - 0.5f64;
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_40452: {
                                                printf(
                                                    b"%10.8f\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*atomic_position.offset(atom_indx as isize))
                                                        .offset(i as isize),
                                                );
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            if debug3 == 1 as ::core::ffi::c_int {
                                'port_c_scope_40434: {
                                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                }
                            }
                        }
                        atom_indx += 1;
                    }
                }
                Ordering_Atomic_Position(atomic_position, start_atom_indx, end_atom_indx);
            }
            atom_type_indx += 1;
        }
    }
    if smallest_species == 0 as ::core::ffi::c_int {
        'port_c_scope_40389: {
            start_atom_indx = 0 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_40390: {
            start_atom_indx =
                *atom_species.offset((smallest_species - 1 as ::core::ffi::c_int) as isize);
        }
    }
    *markone.offset(0 as ::core::ffi::c_int as isize) = *(*atomic_position
        .offset(start_atom_indx as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *markone.offset(1 as ::core::ffi::c_int as isize) = *(*atomic_position
        .offset(start_atom_indx as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *markone.offset(2 as ::core::ffi::c_int as isize) = *(*atomic_position
        .offset(start_atom_indx as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    ptrans_num = 3 as ::core::ffi::c_int;
    'port_c_scope_38349: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_40323: {
                *(*ptran_vec.offset(i as isize)).offset(i as isize) = 1.0f64;
            }
            i += 1;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_40296: {
            printf(
                b"MARKED atom is %12.8f%12.8f%12.8f\n\0" as *const u8 as *const ::core::ffi::c_char,
                *markone.offset(0 as ::core::ffi::c_int as isize),
                *markone.offset(1 as ::core::ffi::c_int as isize),
                *markone.offset(2 as ::core::ffi::c_int as isize),
            );
        }
    }
    'port_c_scope_38351: {
        atom_indx = start_atom_indx + 1 as ::core::ffi::c_int;
        while atom_indx < *atom_species.offset(smallest_species as isize) {
            'port_c_scope_39423: {
                *trans_vec.offset(0 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                    - *markone.offset(0 as ::core::ffi::c_int as isize);
                *trans_vec.offset(1 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    - *markone.offset(1 as ::core::ffi::c_int as isize);
                *trans_vec.offset(2 as ::core::ffi::c_int as isize) = *(*atomic_position
                    .offset(atom_indx as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                    - *markone.offset(2 as ::core::ffi::c_int as isize);
                *trans_vec.offset(0 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(0 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                *trans_vec.offset(1 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(1 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                *trans_vec.offset(2 as ::core::ffi::c_int as isize) = fmod(
                    *trans_vec.offset(2 as ::core::ffi::c_int as isize) + 1000.0f64,
                    1.0f64,
                );
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_40138: {
                        printf(
                            b"atom %2d and \0" as *const u8 as *const ::core::ffi::c_char,
                            atom_indx,
                        );
                        printf(
                            b"TRANS_VEC %12.8f%12.8f%12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *trans_vec.offset(0 as ::core::ffi::c_int as isize),
                            *trans_vec.offset(1 as ::core::ffi::c_int as isize),
                            *trans_vec.offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                }
                if fabs(*trans_vec.offset(0 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_40117: {
                        *trans_vec.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if fabs(*trans_vec.offset(0 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_40096: {
                        *trans_vec.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if fabs(*trans_vec.offset(0 as ::core::ffi::c_int as isize) - 1.0f64)
                    < CGlobals::smallvalue
                {
                    'port_c_scope_40075: {
                        *trans_vec.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                    }
                }
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_40065: {
                        printf(
                            b"applying TRANSLATION vectors:\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                }
                'port_c_scope_39435: {
                    atom_type_indx = 0 as ::core::ffi::c_int;
                    while atom_type_indx < atom_type {
                        'port_c_scope_39830: {
                            if atom_type_indx == 0 as ::core::ffi::c_int {
                                'port_c_scope_40036: {
                                    start_atom_indx = 0 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_40037: {
                                    start_atom_indx = *atom_species.offset(
                                        (atom_type_indx - 1 as ::core::ffi::c_int) as isize,
                                    );
                                }
                            }
                            end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                            'port_c_scope_39833: {
                                atom_indx2 = start_atom_indx;
                                while atom_indx2 < end_atom_indx {
                                    'port_c_scope_39847: {
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_40007: {
                                                printf(
                                                    b"atom %3d \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    atom_indx2,
                                                );
                                            }
                                        }
                                        'port_c_scope_39849: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 3 as ::core::ffi::c_int {
                                                'port_c_scope_39864: {
                                                    if debug3 == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_39980: {
                                                            printf(
                                                                b"%12.8f-->\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*atomic_position
                                                                    .offset(atom_indx2 as isize))
                                                                .offset(i as isize),
                                                            );
                                                        }
                                                    }
                                                    *(*roted_xyz.offset(atom_indx2 as isize))
                                                        .offset(i as isize) = *(*atomic_position
                                                        .offset(atom_indx2 as isize))
                                                    .offset(i as isize)
                                                        + *trans_vec.offset(i as isize);
                                                    *(*roted_xyz.offset(atom_indx2 as isize))
                                                        .offset(i as isize) = *(*roted_xyz
                                                        .offset(atom_indx2 as isize))
                                                    .offset(i as isize)
                                                        - floor(
                                                            *(*roted_xyz
                                                                .offset(atom_indx2 as isize))
                                                            .offset(i as isize),
                                                        );
                                                    *(*roted_xyz.offset(atom_indx2 as isize))
                                                        .offset(i as isize) = fmod(
                                                        *(*roted_xyz.offset(atom_indx2 as isize))
                                                            .offset(i as isize)
                                                            + 1000.5f64,
                                                        1.0f64,
                                                    ) - 0.5f64;
                                                    if debug3 == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_39871: {
                                                            printf(
                                                                b"%10.8f\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*roted_xyz
                                                                    .offset(atom_indx2 as isize))
                                                                .offset(i as isize),
                                                            );
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        if debug3 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_39852: {
                                                printf(
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                    atom_indx2 += 1;
                                }
                            }
                            Ordering_Atomic_Position(roted_xyz, start_atom_indx, end_atom_indx);
                        }
                        atom_type_indx += 1;
                    }
                }
                pure_point = 0 as ::core::ffi::c_int;
                'port_c_scope_39437: {
                    atom_type_indx = 0 as ::core::ffi::c_int;
                    while atom_type_indx < atom_type {
                        if atom_type_indx == 0 as ::core::ffi::c_int {
                            'port_c_scope_39796: {
                                start_atom_indx = 0 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_39797: {
                                start_atom_indx = *atom_species
                                    .offset((atom_type_indx - 1 as ::core::ffi::c_int) as isize);
                            }
                        }
                        end_atom_indx = *atom_species.offset(atom_type_indx as isize);
                        'port_c_scope_39512: {
                            atom_indx2 = start_atom_indx;
                            while atom_indx2 < end_atom_indx {
                                *diff_vec.offset(0 as ::core::ffi::c_int as isize) =
                                    *(*atomic_position.offset(atom_indx2 as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        - *(*roted_xyz.offset(atom_indx2 as isize))
                                            .offset(0 as ::core::ffi::c_int as isize);
                                *diff_vec.offset(1 as ::core::ffi::c_int as isize) =
                                    *(*atomic_position.offset(atom_indx2 as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*roted_xyz.offset(atom_indx2 as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                *diff_vec.offset(2 as ::core::ffi::c_int as isize) =
                                    *(*atomic_position.offset(atom_indx2 as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*roted_xyz.offset(atom_indx2 as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                *diff_vec.offset(0 as ::core::ffi::c_int as isize) = fmod(
                                    *diff_vec.offset(0 as ::core::ffi::c_int as isize) + 1000.0f64,
                                    1.0f64,
                                );
                                *diff_vec.offset(1 as ::core::ffi::c_int as isize) = fmod(
                                    *diff_vec.offset(1 as ::core::ffi::c_int as isize) + 1000.0f64,
                                    1.0f64,
                                );
                                *diff_vec.offset(2 as ::core::ffi::c_int as isize) = fmod(
                                    *diff_vec.offset(2 as ::core::ffi::c_int as isize) + 1000.0f64,
                                    1.0f64,
                                );
                                if fabs(*diff_vec.offset(0 as ::core::ffi::c_int as isize) - 1.0f64)
                                    < CGlobals::smallvalue
                                {
                                    'port_c_scope_39634: {
                                        *diff_vec.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                                    }
                                }
                                if fabs(*diff_vec.offset(1 as ::core::ffi::c_int as isize) - 1.0f64)
                                    < CGlobals::smallvalue
                                {
                                    'port_c_scope_39613: {
                                        *diff_vec.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                                    }
                                }
                                if fabs(*diff_vec.offset(2 as ::core::ffi::c_int as isize) - 1.0f64)
                                    < CGlobals::smallvalue
                                {
                                    'port_c_scope_39592: {
                                        *diff_vec.offset(2 as ::core::ffi::c_int as isize) = 0.0f64;
                                    }
                                }
                                if fabs(*diff_vec.offset(0 as ::core::ffi::c_int as isize))
                                    < CGlobals::smallvalue
                                    && fabs(*diff_vec.offset(1 as ::core::ffi::c_int as isize))
                                        < CGlobals::smallvalue
                                    && fabs(*diff_vec.offset(2 as ::core::ffi::c_int as isize))
                                        < CGlobals::smallvalue
                                {
                                    'port_c_scope_39535: {
                                        pure_point = 1 as ::core::ffi::c_int;
                                    }
                                    atom_indx2 += 1;
                                } else {
                                    pure_point = 0 as ::core::ffi::c_int;
                                    if debug3 == 1 as ::core::ffi::c_int {
                                        'port_c_scope_39541: {
                                            printf(
                                                b"NOT TRANSLATED!!!!!\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    break;
                                }
                            }
                        }
                        if pure_point == 0 as ::core::ffi::c_int {
                            break;
                        }
                        atom_type_indx += 1;
                    }
                }
                if pure_point == 1 as ::core::ffi::c_int {
                    'port_c_scope_39440: {
                        if debug3 == 1 as ::core::ffi::c_int {
                            'port_c_scope_39491: {
                                printf(
                                    b"OK find one! ptrans_num=%2d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    ptrans_num,
                                );
                            }
                        }
                        *(*ptran_vec.offset(ptrans_num as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            *trans_vec.offset(0 as ::core::ffi::c_int as isize);
                        *(*ptran_vec.offset(ptrans_num as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            *trans_vec.offset(1 as ::core::ffi::c_int as isize);
                        *(*ptran_vec.offset(ptrans_num as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            *trans_vec.offset(2 as ::core::ffi::c_int as isize);
                        ptrans_num += 1;
                    }
                }
            }
            atom_indx += 1;
        }
    }
    if ptrans_num == 3 as ::core::ffi::c_int {
        'port_c_scope_39270: {
            printf(
                b"Original cell was already a primitive cell.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            *npcell = 1 as ::core::ffi::c_int;
            'port_c_scope_39273: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_39364: {
                        'port_c_scope_39365: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_39369: {
                                    *(*platt.offset(i as isize)).offset(j as isize) =
                                        *(*lattice_vector.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_39274: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_39340: {
                        *pcell_parameters.offset(i as isize) = *cell_parameters.offset(i as isize);
                    }
                    i += 1;
                }
            }
            'port_c_scope_39275: {
                k = 0 as ::core::ffi::c_int;
                while k < atom_num {
                    'port_c_scope_39317: {
                        free(*roted_xyz.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(roted_xyz as *mut ::core::ffi::c_void);
            free(markone as *mut ::core::ffi::c_void);
            free(tmp_vec as *mut ::core::ffi::c_void);
            free(diff_vec as *mut ::core::ffi::c_void);
            free(trans_vec as *mut ::core::ffi::c_void);
            return bravais_type;
        }
    }
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_39258: {
            printf(
                b"before ordering, ptrans_num=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                ptrans_num,
            );
        }
    }
    Ordering_Atomic_Position(ptran_vec, 0 as ::core::ffi::c_int, ptrans_num);
    'port_c_scope_38355: {
        i = 1 as ::core::ffi::c_int;
        while i < ptrans_num {
            if fabs(
                *(*ptran_vec.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                    - *(*ptran_vec.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize),
            ) > CGlobals::smallvalue
            {
                ip = i - 1 as ::core::ffi::c_int;
                jp = i;
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_39194: {
                        printf(
                            b"ip=%d,jp=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            ip,
                            jp,
                        );
                    }
                }
                break;
            } else {
                i += 1;
            }
        }
    }
    *markone.offset(0 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(jp as isize)).offset(0 as ::core::ffi::c_int as isize);
    *markone.offset(1 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(jp as isize)).offset(1 as ::core::ffi::c_int as isize);
    *markone.offset(2 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(jp as isize)).offset(2 as ::core::ffi::c_int as isize);
    'port_c_scope_38359: {
        i = 1 as ::core::ffi::c_int;
        while i < ip + 1 as ::core::ffi::c_int {
            if fabs(
                *(*ptran_vec.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                    - *(*ptran_vec.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
            ) > CGlobals::smallvalue
            {
                kp = i;
                if debug3 == 1 as ::core::ffi::c_int {
                    'port_c_scope_39088: {
                        printf(b"kp=%d\n\0" as *const u8 as *const ::core::ffi::c_char, kp);
                    }
                }
                break;
            } else {
                i += 1;
            }
        }
    }
    *tmp_vec.offset(0 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(kp as isize)).offset(0 as ::core::ffi::c_int as isize);
    *tmp_vec.offset(1 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(kp as isize)).offset(1 as ::core::ffi::c_int as isize);
    *tmp_vec.offset(2 as ::core::ffi::c_int as isize) =
        *(*ptran_vec.offset(kp as isize)).offset(2 as ::core::ffi::c_int as isize);
    *diff_vec.offset(0 as ::core::ffi::c_int as isize) = *(*ptran_vec
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *diff_vec.offset(1 as ::core::ffi::c_int as isize) = *(*ptran_vec
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *diff_vec.offset(2 as ::core::ffi::c_int as isize) = *(*ptran_vec
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *(*platt.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        *markone.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
            + *markone.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
            + *markone.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
    *(*platt.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        *markone.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            + *markone.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
            + *markone.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
    *(*platt.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        *markone.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            + *markone.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            + *markone.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
    *(*platt.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        *tmp_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
    *(*platt.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        *tmp_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
    *(*platt.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        *tmp_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            + *tmp_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
    *(*platt.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        *diff_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
    *(*platt.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        *diff_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
    *(*platt.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        *diff_vec.offset(0 as ::core::ffi::c_int as isize)
            * *(*lattice_vector.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(1 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            + *diff_vec.offset(2 as ::core::ffi::c_int as isize)
                * *(*lattice_vector.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
    pcell_brav = Finding_Bravais_Lattice_Type(platt, pcell_parameters);
    cellvol = Cal_Cell_Volume(lattice_vector);
    pcellvol = Cal_Cell_Volume(platt);
    if debug3 == 1 as ::core::ffi::c_int {
        'port_c_scope_38491: {
            printf(
                b"Original cell's volume=%10.5f. Primitive cell 's volume=%10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                cellvol,
                pcellvol,
            );
        }
    }
    cellvol = cellvol / pcellvol;
    if (cellvol - cellvol as ::core::ffi::c_int as ::core::ffi::c_double) < CGlobals::smallvalue {
        'port_c_scope_38451: {
            *npcell = cellvol as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_38452: {
            *npcell = cellvol as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_38381: {
        k = 0 as ::core::ffi::c_int;
        while k < atom_num {
            'port_c_scope_38429: {
                free(*roted_xyz.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(roted_xyz as *mut ::core::ffi::c_void);
    free(markone as *mut ::core::ffi::c_void);
    free(tmp_vec as *mut ::core::ffi::c_void);
    free(diff_vec as *mut ::core::ffi::c_void);
    free(trans_vec as *mut ::core::ffi::c_void);
    return pcell_brav;
}
#[no_mangle]
pub unsafe extern "C" fn Generate_MP_Special_Kpt(
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut sym_op: *mut *mut *mut ::core::ffi::c_int,
    mut op_num: ::core::ffi::c_int,
    mut pureGsym: *mut *mut *mut ::core::ffi::c_int,
    mut pureG_num: ::core::ffi::c_int,
    mut shift: *mut ::core::ffi::c_double,
    mut KGrids1: *mut ::core::ffi::c_double,
    mut KGrids2: *mut ::core::ffi::c_double,
    mut KGrids3: *mut ::core::ffi::c_double,
    mut T_k_op: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut kpt_num: ::core::ffi::c_int = 0;
    let mut ktest: ::core::ffi::c_int = 0;
    let mut ktmp: [[::core::ffi::c_double; 3]; 48] = [[0.; 3]; 48];
    let mut kx: ::core::ffi::c_double = 0.;
    let mut ky: ::core::ffi::c_double = 0.;
    let mut kz: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut s: ::core::ffi::c_int = 0;
    let mut itst: ::core::ffi::c_int = 0;
    let mut ksym: ::core::ffi::c_int = 0;
    let mut whetherNonEquiv: ::core::ffi::c_int = 0;
    let mut tmpWeight: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: ::core::ffi::c_char = 0;
    kpt_num = 0 as ::core::ffi::c_int;
    tmpWeight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((8 as ::core::ffi::c_int * knum_i * knum_j * knum_k) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_12630: {
        i = 0 as ::core::ffi::c_int;
        while i < 8 as ::core::ffi::c_int * knum_i * knum_j * knum_k {
            'port_c_scope_13901: {
                *tmpWeight.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    if debug4 == 1 as ::core::ffi::c_int {
        'port_c_scope_13884: {
            printf(
                b"pureG number is %2d, and op_num=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                pureG_num,
                op_num,
            );
        }
    }
    'port_c_scope_12632: {
        p = 0 as ::core::ffi::c_int;
        while p < knum_k {
            'port_c_scope_12676: {
                'port_c_scope_12677: {
                    r = 0 as ::core::ffi::c_int;
                    while r < knum_j {
                        'port_c_scope_12681: {
                            'port_c_scope_12682: {
                                s = 0 as ::core::ffi::c_int;
                                while s < knum_i {
                                    'port_c_scope_12686: {
                                        ktmp[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize] = (s
                                            as ::core::ffi::c_double
                                            + *shift.offset(0 as ::core::ffi::c_int as isize))
                                            / knum_i as ::core::ffi::c_double;
                                        ktmp[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize] = (r
                                            as ::core::ffi::c_double
                                            + *shift.offset(1 as ::core::ffi::c_int as isize))
                                            / knum_j as ::core::ffi::c_double;
                                        ktmp[0 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize] = (p
                                            as ::core::ffi::c_double
                                            + *shift.offset(2 as ::core::ffi::c_int as isize))
                                            / knum_k as ::core::ffi::c_double;
                                        if debug4 == 1 as ::core::ffi::c_int {
                                            'port_c_scope_13757: {
                                                printf(
                                                    b"%10.5f%10.5f%10.5f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    ktmp[0 as ::core::ffi::c_int as usize]
                                                        [0 as ::core::ffi::c_int as usize],
                                                    ktmp[0 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize],
                                                    ktmp[0 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize],
                                                );
                                            }
                                        }
                                        ktest = 0 as ::core::ffi::c_int;
                                        'port_c_scope_12692: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < pureG_num {
                                                'port_c_scope_13272: {
                                                    kx = ktmp[0 as ::core::ffi::c_int as usize]
                                                        [0 as ::core::ffi::c_int as usize]
                                                        * *(*(*pureGsym.offset(k as isize)).offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double;
                                                    ky = ktmp[0 as ::core::ffi::c_int as usize]
                                                        [0 as ::core::ffi::c_int as usize]
                                                        * *(*(*pureGsym.offset(k as isize)).offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double;
                                                    kz = ktmp[0 as ::core::ffi::c_int as usize]
                                                        [0 as ::core::ffi::c_int as usize]
                                                        * *(*(*pureGsym.offset(k as isize)).offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                        + ktmp[0 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                            * *(*(*pureGsym.offset(k as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double;
                                                    kx = kx - floor(kx);
                                                    kx = fmod(
                                                        kx + 1000.5f64
                                                            - 0.5f64 * CGlobals::smallvalue,
                                                        1.0f64,
                                                    ) - 0.5f64
                                                        + 0.5f64 * CGlobals::smallvalue;
                                                    ky = ky - floor(ky);
                                                    ky = fmod(
                                                        ky + 1000.5f64
                                                            - 0.5f64 * CGlobals::smallvalue,
                                                        1.0f64,
                                                    ) - 0.5f64
                                                        + 0.5f64 * CGlobals::smallvalue;
                                                    kz = kz - floor(kz);
                                                    kz = fmod(
                                                        kz + 1000.5f64
                                                            - 0.5f64 * CGlobals::smallvalue,
                                                        1.0f64,
                                                    ) - 0.5f64
                                                        + 0.5f64 * CGlobals::smallvalue;
                                                    whetherNonEquiv = 1 as ::core::ffi::c_int;
                                                    'port_c_scope_13283: {
                                                        itst = 0 as ::core::ffi::c_int;
                                                        while itst < ktest {
                                                            'port_c_scope_13348: {
                                                                if fabs(
                                                                    kx - ktmp[itst as usize][0
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                ) < CGlobals::smallvalue
                                                                    && fabs(
                                                                        ky - ktmp[itst as usize][1
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ) < CGlobals::smallvalue
                                                                    && fabs(
                                                                        kz - ktmp[itst as usize][2
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ) < CGlobals::smallvalue
                                                                {
                                                                    'port_c_scope_13351: {
                                                                        whetherNonEquiv =
                                                                            0 as ::core::ffi::c_int;
                                                                        if debug4 == 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_13355: {
                                                                                printf(
                                                                                    b"k=%2d,existing with itst=%2d and ktest=%2d\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    k,
                                                                                    itst,
                                                                                    ktest,
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            itst += 1;
                                                        }
                                                    }
                                                    if whetherNonEquiv == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_13286: {
                                                            ktmp[ktest as usize][0
                                                                as ::core::ffi::c_int
                                                                as usize] = kx;
                                                            ktmp[ktest as usize][1
                                                                as ::core::ffi::c_int
                                                                as usize] = ky;
                                                            ktmp[ktest as usize][2
                                                                as ::core::ffi::c_int
                                                                as usize] = kz;
                                                            ktest += 1;
                                                            if debug4 == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_13293: {
                                                                    printf(
                                                                        b"k=%2d,Find one! ktest=%5d\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        k,
                                                                        ktest,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                        'port_c_scope_12693: {
                                            itst = 0 as ::core::ffi::c_int;
                                            while itst < ktest {
                                                'port_c_scope_12697: {
                                                    whetherNonEquiv = 1 as ::core::ffi::c_int;
                                                    'port_c_scope_12699: {
                                                        ksym = 0 as ::core::ffi::c_int;
                                                        while ksym < op_num {
                                                            kx = *(*(*sym_op.offset(ksym as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * ktmp[itst as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][2
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                            ky = *(*(*sym_op.offset(ksym as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * ktmp[itst as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][2
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                            kz = *(*(*sym_op.offset(ksym as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * ktmp[itst as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                + *(*(*sym_op
                                                                    .offset(ksym as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * ktmp[itst as usize][2
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                            kx = kx - floor(kx);
                                                            kx = fmod(
                                                                kx + 1000.5f64
                                                                    - 0.5f64 * CGlobals::smallvalue,
                                                                1.0f64,
                                                            ) - 0.5f64
                                                                + 0.5f64 * CGlobals::smallvalue;
                                                            ky = ky - floor(ky);
                                                            ky = fmod(
                                                                ky + 1000.5f64
                                                                    - 0.5f64 * CGlobals::smallvalue,
                                                                1.0f64,
                                                            ) - 0.5f64
                                                                + 0.5f64 * CGlobals::smallvalue;
                                                            kz = kz - floor(kz);
                                                            kz = fmod(
                                                                kz + 1000.5f64
                                                                    - 0.5f64 * CGlobals::smallvalue,
                                                                1.0f64,
                                                            ) - 0.5f64
                                                                + 0.5f64 * CGlobals::smallvalue;
                                                            'port_c_scope_12841: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < kpt_num {
                                                                    if fabs(
                                                                        kx - *KGrids1
                                                                            .offset(i as isize),
                                                                    ) < CGlobals::smallvalue
                                                                        && fabs(
                                                                            ky - *KGrids2
                                                                                .offset(i as isize),
                                                                        ) < CGlobals::smallvalue
                                                                        && fabs(
                                                                            kz - *KGrids3
                                                                                .offset(i as isize),
                                                                        ) < CGlobals::smallvalue
                                                                    {
                                                                        whetherNonEquiv =
                                                                            0 as ::core::ffi::c_int;
                                                                        *tmpWeight.offset(i as isize)
                                                                            += (pureG_num / ktest) as ::core::ffi::c_double;
                                                                        break;
                                                                    } else {
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            if whetherNonEquiv
                                                                == 0 as ::core::ffi::c_int
                                                            {
                                                                break;
                                                            }
                                                            ksym += 1;
                                                        }
                                                    }
                                                    if whetherNonEquiv == 1 as ::core::ffi::c_int {
                                                        'port_c_scope_12702: {
                                                            if kpt_num
                                                                >= 8 as ::core::ffi::c_int
                                                                    * knum_i
                                                                    * knum_j
                                                                    * knum_k
                                                            {
                                                                'port_c_scope_12789: {
                                                                    printf(
                                                                        b"!***************!\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    printf(
                                                                        b"!Something Error!\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    printf(
                                                                        b"!***************!\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    return 0 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                            *KGrids1.offset(kpt_num as isize) =
                                                                ktmp[itst as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize];
                                                            *KGrids2.offset(kpt_num as isize) =
                                                                ktmp[itst as usize][1
                                                                    as ::core::ffi::c_int
                                                                    as usize];
                                                            *KGrids3.offset(kpt_num as isize) =
                                                                ktmp[itst as usize][2
                                                                    as ::core::ffi::c_int
                                                                    as usize];
                                                            *tmpWeight.offset(kpt_num as isize) =
                                                                (pureG_num / ktest)
                                                                    as ::core::ffi::c_double;
                                                            kpt_num += 1;
                                                            if debug4 == 1 as ::core::ffi::c_int {
                                                                'port_c_scope_12711: {
                                                                    printf(
                                                                        b"kpt_num=%2d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        kpt_num,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                itst += 1;
                                            }
                                        }
                                    }
                                    s += 1;
                                }
                            }
                        }
                        r += 1;
                    }
                }
            }
            p += 1;
        }
    }
    'port_c_scope_12633: {
        j = 0 as ::core::ffi::c_int;
        while j < kpt_num {
            'port_c_scope_12649: {
                *T_k_op.offset(j as isize) = *tmpWeight.offset(j as isize) as ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    free(tmpWeight as *mut ::core::ffi::c_void);
    return kpt_num;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut GL_NormK: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 104];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Weight: [::core::ffi::c_double; 104];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut ref_diff_charge_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut restart_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut DFT_DATA_PATH: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_file: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_RotMat_for_Real_Func:
            *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Projector_Hybridize_Matrix:
            *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx: *mut EXX_t;
    }
    #[no_mangle]
    pub static mut smallvalue: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut pi: ::core::ffi::c_double = 0.;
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
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
