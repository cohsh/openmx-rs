// Original source: source/Calc_optical.c.
// /**********************************************************************
//   Calc_optical.c:
//
//      Calc_optical.c is a subroutine to calculate electric conductivity
//      and dielectric function, and related optical properties.
//
//   Log of Calc_optical.c:
//
//      3/September/2018  Released by YT Lee
//     16/December /2019  Updated  by YT Lee
//     30/July     /2021  Updated  by YT Lee
//       (1) Update the code of optical calculations in collinear case. [1,2]
//       (2) Add a function to calculate optical properties of a material
//       in the non-collinear case by [2].
//       (3) Remove a redundant option of matieral's type (metal/insulator).
//
//   References:
//   [1] PRB 102 (7), 143251 (2020) for collinear case (numerical approach).
//   [2] PRB 98 (11), 115115 (2018) for collinear and non-collinear cases.
//
// ***********************************************************************/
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
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn Cadd(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cmul(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Conjg(z: dcomplex) -> dcomplex;
    fn RCmul(x: ::core::ffi::c_double, a: dcomplex) -> dcomplex;

    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Reduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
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
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Op = *mut ompi_op_t;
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const PIx2: ::core::ffi::c_double = 6.2831853071795864769252f64;

#[no_mangle]
pub unsafe extern "C" fn Set_MPIworld_for_optical(
    mut myid_for_MPIWD2: ::core::ffi::c_int,
    mut numprocs_for_MPIWD2: ::core::ffi::c_int,
) {
    CGlobals::myid2 = myid_for_MPIWD2;
    CGlobals::numprocs2 = numprocs_for_MPIWD2;
}
#[no_mangle]
pub unsafe extern "C" fn Free_optical_1() {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    'port_c_scope_30956: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_30967: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_31099: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_31100: {
                        tno0 = *CGlobals::Spe_Total_CNO
                            .offset(*CGlobals::WhatSpecies.offset(Gc_AN as isize) as isize);
                    }
                }
                'port_c_scope_30969: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_30985: {
                            'port_c_scope_30986: {
                                CGlobals::k = 0 as ::core::ffi::c_int;
                                while CGlobals::k < tno0 {
                                    'port_c_scope_31006: {
                                        'port_c_scope_31007: {
                                            CGlobals::l = 0 as ::core::ffi::c_int;
                                            while CGlobals::l
                                                < *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(
                                                        *(*CGlobals::natn.offset(Gc_AN as isize))
                                                            .offset(h_AN as isize)
                                                            as isize,
                                                    )
                                                        as isize,
                                                )
                                            {
                                                free(
                                                    *(*(*(*CGlobals::MME_allorb
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .offset(CGlobals::l as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                                CGlobals::l += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::MME_allorb.offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(CGlobals::k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    CGlobals::k += 1;
                                }
                            }
                            free(
                                *(*CGlobals::MME_allorb.offset(Gc_AN as isize))
                                    .offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::MME_allorb.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::MME_allorb as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Free_optical_2(mut n: ::core::ffi::c_int) {
    'port_c_scope_18827: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_19045: {
                'port_c_scope_19046: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_19061: {
                            'port_c_scope_19062: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    free(
                                        *(*(*CGlobals::cd_tensor.offset(CGlobals::l as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    CGlobals::j += 1;
                                }
                            }
                            free(
                                *(*CGlobals::cd_tensor.offset(CGlobals::l as isize))
                                    .offset(CGlobals::i as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        CGlobals::i += 1;
                    }
                }
                free(*CGlobals::cd_tensor.offset(CGlobals::l as isize) as *mut ::core::ffi::c_void);
            }
            CGlobals::l += 1;
        }
    }
    free(CGlobals::cd_tensor as *mut ::core::ffi::c_void);
    'port_c_scope_18829: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_18957: {
                'port_c_scope_18958: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_18973: {
                            'port_c_scope_18974: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    free(
                                        *(*(*CGlobals::df_tensor.offset(CGlobals::l as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    CGlobals::j += 1;
                                }
                            }
                            free(
                                *(*CGlobals::df_tensor.offset(CGlobals::l as isize))
                                    .offset(CGlobals::i as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        CGlobals::i += 1;
                    }
                }
                free(*CGlobals::df_tensor.offset(CGlobals::l as isize) as *mut ::core::ffi::c_void);
            }
            CGlobals::l += 1;
        }
    }
    free(CGlobals::df_tensor as *mut ::core::ffi::c_void);
    'port_c_scope_18831: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_18901: {
                'port_c_scope_18902: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        free(
                            *(*CGlobals::cd_tensor_omega0.offset(CGlobals::l as isize))
                                .offset(CGlobals::i as isize)
                                as *mut ::core::ffi::c_void,
                        );
                        CGlobals::i += 1;
                    }
                }
                free(*CGlobals::cd_tensor_omega0.offset(CGlobals::l as isize)
                    as *mut ::core::ffi::c_void);
            }
            CGlobals::l += 1;
        }
    }
    free(CGlobals::cd_tensor_omega0 as *mut ::core::ffi::c_void);
    'port_c_scope_18833: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_18845: {
                'port_c_scope_18846: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        free(
                            *(*CGlobals::df_tensor_omega0.offset(CGlobals::l as isize))
                                .offset(CGlobals::i as isize)
                                as *mut ::core::ffi::c_void,
                        );
                        CGlobals::i += 1;
                    }
                }
                free(*CGlobals::df_tensor_omega0.offset(CGlobals::l as isize)
                    as *mut ::core::ffi::c_void);
            }
            CGlobals::l += 1;
        }
    }
    free(CGlobals::df_tensor_omega0 as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Initialize_optical() {
    CGlobals::eta = CGlobals::CDDF_FWHM / eV2Hartree;
    CGlobals::eta2 = CGlobals::eta * CGlobals::eta;
    CGlobals::range_Ha = (CGlobals::CDDF_max_eV - CGlobals::CDDF_min_eV) / eV2Hartree;
    CGlobals::step = CGlobals::range_Ha / CGlobals::CDDF_freq_grid_number as ::core::ffi::c_double;
    CGlobals::CDDF_freq_grid_total_number =
        (CGlobals::CDDF_freq_grid_number as ::core::ffi::c_double
            + CGlobals::CDDF_FWHM / (CGlobals::step * eV2Hartree)) as ::core::ffi::c_int;
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_12697: {
            CGlobals::total_spins = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_12700: {
            CGlobals::total_spins = 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_12703: {
            CGlobals::total_spins = 4 as ::core::ffi::c_int;
        }
    }
    CGlobals::cd_tensor = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::total_spins as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_12177: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_12553: {
                let fresh0 = &raw mut *CGlobals::cd_tensor.offset(CGlobals::l as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::d as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_12555: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_12559: {
                            let fresh1 = &raw mut *(*CGlobals::cd_tensor
                                .offset(CGlobals::l as isize))
                            .offset(CGlobals::i as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::d as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_12561: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    'port_c_scope_12565: {
                                        let fresh2 = &raw mut *(*(*CGlobals::cd_tensor
                                            .offset(CGlobals::l as isize))
                                        .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    CGlobals::CDDF_freq_grid_total_number as size_t,
                                                ),
                                        )
                                            as *mut dcomplex;
                                        'port_c_scope_12567: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                *(*(*(*CGlobals::cd_tensor
                                                    .offset(CGlobals::l as isize))
                                                .offset(CGlobals::i as isize))
                                                .offset(CGlobals::j as isize))
                                                .offset(CGlobals::k as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                                CGlobals::k += 1;
                                            }
                                        }
                                    }
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            CGlobals::l += 1;
        }
    }
    CGlobals::df_tensor = malloc(
        (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::total_spins as size_t),
    ) as *mut *mut *mut *mut dcomplex;
    'port_c_scope_12179: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_12405: {
                let fresh3 = &raw mut *CGlobals::df_tensor.offset(CGlobals::l as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::d as size_t),
                ) as *mut *mut *mut dcomplex;
                'port_c_scope_12407: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_12411: {
                            let fresh4 = &raw mut *(*CGlobals::df_tensor
                                .offset(CGlobals::l as isize))
                            .offset(CGlobals::i as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::d as size_t),
                            ) as *mut *mut dcomplex;
                            'port_c_scope_12413: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    'port_c_scope_12417: {
                                        let fresh5 = &raw mut *(*(*CGlobals::df_tensor
                                            .offset(CGlobals::l as isize))
                                        .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize);
                                        *fresh5 = malloc(
                                            (::core::mem::size_of::<dcomplex>() as size_t)
                                                .wrapping_mul(
                                                    CGlobals::CDDF_freq_grid_total_number as size_t,
                                                ),
                                        )
                                            as *mut dcomplex;
                                        'port_c_scope_12419: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                *(*(*(*CGlobals::df_tensor
                                                    .offset(CGlobals::l as isize))
                                                .offset(CGlobals::i as isize))
                                                .offset(CGlobals::j as isize))
                                                .offset(CGlobals::k as isize) =
                                                    Complex(0.0f64, 0.0f64);
                                                CGlobals::k += 1;
                                            }
                                        }
                                    }
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            CGlobals::l += 1;
        }
    }
    CGlobals::cd_tensor_omega0 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::total_spins as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_12181: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_12300: {
                let fresh6 = &raw mut *CGlobals::cd_tensor_omega0.offset(CGlobals::l as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::d as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_12302: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_12306: {
                            let fresh7 = &raw mut *(*CGlobals::cd_tensor_omega0
                                .offset(CGlobals::l as isize))
                            .offset(CGlobals::i as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::d as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_12308: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    *(*(*CGlobals::cd_tensor_omega0
                                        .offset(CGlobals::l as isize))
                                    .offset(CGlobals::i as isize))
                                    .offset(CGlobals::j as isize) = Complex(0.0f64, 0.0f64);
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            CGlobals::l += 1;
        }
    }
    CGlobals::df_tensor_omega0 = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::total_spins as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_12183: {
        CGlobals::l = 0 as ::core::ffi::c_int;
        while CGlobals::l < CGlobals::total_spins {
            'port_c_scope_12187: {
                let fresh8 = &raw mut *CGlobals::df_tensor_omega0.offset(CGlobals::l as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::d as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_12189: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_12193: {
                            let fresh9 = &raw mut *(*CGlobals::df_tensor_omega0
                                .offset(CGlobals::l as isize))
                            .offset(CGlobals::i as isize);
                            *fresh9 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul(CGlobals::d as size_t),
                            ) as *mut dcomplex;
                            'port_c_scope_12195: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    *(*(*CGlobals::df_tensor_omega0
                                        .offset(CGlobals::l as isize))
                                    .offset(CGlobals::i as isize))
                                    .offset(CGlobals::j as isize) = Complex(0.0f64, 0.0f64);
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            CGlobals::l += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Print_optical(
    mut doesPrintCD: ::core::ffi::c_int,
    mut doesPrintDF: ::core::ffi::c_int,
    mut doesPrintOP: ::core::ffi::c_int,
) {
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut k4: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut fname1: [::core::ffi::c_char; 300] = [0; 300];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_23017: {
            if doesPrintCD == 1 as ::core::ffi::c_int {
                'port_c_scope_29317: {
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.cd_re\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# conductivity tensor (real part) , unit = Siemens/meter = Mho/meter = 1/(Ohm*meter)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        ((*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r) / 3.0f64,
                    );
                    'port_c_scope_29324: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_29779: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    ((*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r) / 3.0f64,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.cd_im\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# conductivity tensor (imaginery part) , unit = Siemens/meter = Mho/meter = 1/(Ohm*meter)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        ((*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i) / 3.0f64,
                    );
                    'port_c_scope_29332: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_29342: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    ((*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i) / 3.0f64,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                }
            }
            if doesPrintDF == 1 as ::core::ffi::c_int {
                'port_c_scope_28396: {
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.df_re\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# dielectric function (real part)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        ((*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r + 3 as ::core::ffi::c_int as ::core::ffi::c_double)
                            / 3.0f64,
                    );
                    'port_c_scope_28403: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_28860: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    ((*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r + 3 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        / 3.0f64,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.df_im\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# dielectric function (imaginery part)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        ((*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i) / 3.0f64,
                    );
                    'port_c_scope_28411: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_28421: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    ((*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i) / 3.0f64,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                }
            }
        }
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_23020: {
            if doesPrintCD == 1 as ::core::ffi::c_int {
                'port_c_scope_25729: {
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.cd_re\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# conductivity tensor (real part) , unit = Siemens/meter = Mho/meter = 1/(Ohm*meter)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx~zz=2~10, trace=11, up-xx ~ up-zz=12~20, down-xx ~ down-zz=21~29\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"        up-xx         up-xy         up-xz         up-yx         up-yy         up-yz         up-zx         up-zy         up-zz\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"       down-xx       down-xy       down-xz       down-yx       down-yy       down-yz       down-zx       down-zy       down-zz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r,
                        ((*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r) / 3.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                    );
                    'port_c_scope_25738: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_27074: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    ((*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r) / 3.0f64,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.cd_im\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# conductivity tensor (imaginery part) , unit = Siemens/meter = Mho/meter = 1/(Ohm*meter)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx~zz=2~10, trace=11, up-xx ~ up-zz=12~20, down-xx ~ down-zz=21~29\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"        up-xx         up-xy         up-xz         up-yx         up-yy         up-yz         up-zx         up-zy         up-zz\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"       down-xx       down-xy       down-xz       down-yx       down-yy       down-yz       down-zx       down-zy       down-zz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        ((*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::cd_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i) / 3.0f64,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::cd_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                    );
                    'port_c_scope_25748: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_25758: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    ((*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::cd_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i) / 3.0f64,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::cd_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                }
            }
            if doesPrintDF == 1 as ::core::ffi::c_int {
                'port_c_scope_23024: {
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.df_re\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# dielectric function (real part)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx~zz=2~10, trace=11, up-xx ~ up-zz=12~20, down-xx ~ down-zz=21~29\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"        up-xx         up-xy         up-xz         up-yx         up-yy         up-yz         up-zx         up-zy         up-zz\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"       down-xx       down-xy       down-xz       down-yx       down-yy       down-yz       down-zx       down-zy       down-zz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (3 as ::core::ffi::c_int as ::core::ffi::c_double
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .r
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .r) / 3.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .r,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                    );
                    'port_c_scope_23033: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_24375: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r + 1 as ::core::ffi::c_int as ::core::ffi::c_double,
                                    ((*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .r + 3 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        / 3.0f64,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .r,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                    sprintf(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"%s%s.df_im\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp = fopen(
                        &raw mut fname1 as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fprintf(
                        fp,
                        b"# dielectric function (imaginery part)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"# index: energy-grid=1, xx~zz=2~10, trace=11, up-xx ~ up-zz=12~20, down-xx ~ down-zz=21~29\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz   (xx+yy+zz)/3\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"        up-xx         up-xy         up-xz         up-yx         up-yy         up-yz         up-zx         up-zy         up-zz\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b"       down-xx       down-xy       down-xz       down-yx       down-yy       down-yz       down-zx       down-zy       down-zz\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp,
                        b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i,
                        ((*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                                .i
                            + (*(*(*CGlobals::df_tensor_omega0
                                .offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                                .i) / 3.0f64,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .i,
                        (*(*(*CGlobals::df_tensor_omega0.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            .i,
                    );
                    'port_c_scope_23043: {
                        CGlobals::k = 0 as ::core::ffi::c_int;
                        while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                            'port_c_scope_23053: {
                                omega = (CGlobals::k + 1 as ::core::ffi::c_int)
                                    as ::core::ffi::c_double
                                    * CGlobals::step
                                    * eV2Hartree;
                                fprintf(
                                    fp,
                                    b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    omega,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i,
                                    ((*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i
                                        + (*(*(*(*CGlobals::df_tensor
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::k as isize))
                                            .i) / 3.0f64,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                    (*(*(*(*CGlobals::df_tensor.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(CGlobals::k as isize))
                                        .i,
                                );
                            }
                            CGlobals::k += 1;
                        }
                    }
                    fclose(fp);
                }
            }
        }
    }
    if doesPrintOP == 1 as ::core::ffi::c_int {
        'port_c_scope_19146: {
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s%s.refractive_index\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp,
                b"# refractive index\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            let mut refractive_index: [::core::ffi::c_double; 9] = [0.; 9];
            let mut extinction_coefficient: [::core::ffi::c_double; 9] = [0.; 9];
            let mut absorption_coefficient: [::core::ffi::c_double; 9] = [0.; 9];
            let mut reflection_coefficient: [::core::ffi::c_double; 9] = [0.; 9];
            let mut transmission_coefficient: [::core::ffi::c_double; 9] = [0.; 9];
            'port_c_scope_19153: {
                CGlobals::i = 0 as ::core::ffi::c_int;
                while CGlobals::i < CGlobals::d {
                    'port_c_scope_22722: {
                        'port_c_scope_22723: {
                            CGlobals::j = 0 as ::core::ffi::c_int;
                            while CGlobals::j < CGlobals::d {
                                'port_c_scope_22727: {
                                    CGlobals::l = CGlobals::i * CGlobals::d + CGlobals::j;
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_22731: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k1 = sqrt(
                                                k2 * k2
                                                    + (*(*(*CGlobals::df_tensor_omega0.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i * (*(*(*CGlobals::df_tensor_omega0
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i,
                                            );
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_22734: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            k3 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k1 = sqrt(k2 * k2 + k3 * k3);
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                        }
                                    }
                                }
                                CGlobals::j += 1;
                            }
                        }
                    }
                    CGlobals::i += 1;
                }
            }
            fprintf(
                fp,
                b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0.0f64,
                refractive_index[0 as ::core::ffi::c_int as usize],
                refractive_index[1 as ::core::ffi::c_int as usize],
                refractive_index[2 as ::core::ffi::c_int as usize],
                refractive_index[3 as ::core::ffi::c_int as usize],
                refractive_index[4 as ::core::ffi::c_int as usize],
                refractive_index[5 as ::core::ffi::c_int as usize],
                refractive_index[6 as ::core::ffi::c_int as usize],
                refractive_index[7 as ::core::ffi::c_int as usize],
                refractive_index[8 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_19155: {
                CGlobals::k = 0 as ::core::ffi::c_int;
                while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                    'port_c_scope_22309: {
                        omega = (CGlobals::k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * CGlobals::step
                            * eV2Hartree;
                        'port_c_scope_22311: {
                            CGlobals::i = 0 as ::core::ffi::c_int;
                            while CGlobals::i < CGlobals::d {
                                'port_c_scope_22370: {
                                    'port_c_scope_22371: {
                                        CGlobals::j = 0 as ::core::ffi::c_int;
                                        while CGlobals::j < CGlobals::d {
                                            'port_c_scope_22375: {
                                                CGlobals::l =
                                                    CGlobals::i * CGlobals::d + CGlobals::j;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_22379: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(
                                                            k2 * k2
                                                                + (*(*(*(*CGlobals::df_tensor.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i * (*(*(*(*CGlobals::df_tensor
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i,
                                                        );
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                    }
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                    || CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_22382: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        k3 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(k2 * k2 + k3 * k3);
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                    }
                                                }
                                            }
                                            CGlobals::j += 1;
                                        }
                                    }
                                }
                                CGlobals::i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            omega,
                            refractive_index[0 as ::core::ffi::c_int as usize],
                            refractive_index[1 as ::core::ffi::c_int as usize],
                            refractive_index[2 as ::core::ffi::c_int as usize],
                            refractive_index[3 as ::core::ffi::c_int as usize],
                            refractive_index[4 as ::core::ffi::c_int as usize],
                            refractive_index[5 as ::core::ffi::c_int as usize],
                            refractive_index[6 as ::core::ffi::c_int as usize],
                            refractive_index[7 as ::core::ffi::c_int as usize],
                            refractive_index[8 as ::core::ffi::c_int as usize],
                        );
                    }
                    CGlobals::k += 1;
                }
            }
            fclose(fp);
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s%s.extinction\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp,
                b"# extinction coefficient\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_19162: {
                CGlobals::i = 0 as ::core::ffi::c_int;
                while CGlobals::i < CGlobals::d {
                    'port_c_scope_22011: {
                        'port_c_scope_22012: {
                            CGlobals::j = 0 as ::core::ffi::c_int;
                            while CGlobals::j < CGlobals::d {
                                'port_c_scope_22016: {
                                    CGlobals::l = CGlobals::i * CGlobals::d + CGlobals::j;
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_22020: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k1 = sqrt(
                                                k2 * k2
                                                    + (*(*(*CGlobals::df_tensor_omega0.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i * (*(*(*CGlobals::df_tensor_omega0
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i,
                                            );
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_22023: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            k3 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k1 = sqrt(k2 * k2 + k3 * k3);
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    }
                                }
                                CGlobals::j += 1;
                            }
                        }
                    }
                    CGlobals::i += 1;
                }
            }
            fprintf(
                fp,
                b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0.0f64,
                extinction_coefficient[0 as ::core::ffi::c_int as usize],
                extinction_coefficient[1 as ::core::ffi::c_int as usize],
                extinction_coefficient[2 as ::core::ffi::c_int as usize],
                extinction_coefficient[3 as ::core::ffi::c_int as usize],
                extinction_coefficient[4 as ::core::ffi::c_int as usize],
                extinction_coefficient[5 as ::core::ffi::c_int as usize],
                extinction_coefficient[6 as ::core::ffi::c_int as usize],
                extinction_coefficient[7 as ::core::ffi::c_int as usize],
                extinction_coefficient[8 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_19164: {
                CGlobals::k = 0 as ::core::ffi::c_int;
                while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                    'port_c_scope_21598: {
                        omega = (CGlobals::k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * CGlobals::step
                            * eV2Hartree;
                        'port_c_scope_21600: {
                            CGlobals::i = 0 as ::core::ffi::c_int;
                            while CGlobals::i < CGlobals::d {
                                'port_c_scope_21659: {
                                    'port_c_scope_21660: {
                                        CGlobals::j = 0 as ::core::ffi::c_int;
                                        while CGlobals::j < CGlobals::d {
                                            'port_c_scope_21664: {
                                                CGlobals::l =
                                                    CGlobals::i * CGlobals::d + CGlobals::j;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_21668: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(
                                                            k2 * k2
                                                                + (*(*(*(*CGlobals::df_tensor.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i * (*(*(*(*CGlobals::df_tensor
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i,
                                                        );
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                    || CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_21671: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        k3 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(k2 * k2 + k3 * k3);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                }
                                            }
                                            CGlobals::j += 1;
                                        }
                                    }
                                }
                                CGlobals::i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            omega,
                            extinction_coefficient[0 as ::core::ffi::c_int as usize],
                            extinction_coefficient[1 as ::core::ffi::c_int as usize],
                            extinction_coefficient[2 as ::core::ffi::c_int as usize],
                            extinction_coefficient[3 as ::core::ffi::c_int as usize],
                            extinction_coefficient[4 as ::core::ffi::c_int as usize],
                            extinction_coefficient[5 as ::core::ffi::c_int as usize],
                            extinction_coefficient[6 as ::core::ffi::c_int as usize],
                            extinction_coefficient[7 as ::core::ffi::c_int as usize],
                            extinction_coefficient[8 as ::core::ffi::c_int as usize],
                        );
                    }
                    CGlobals::k += 1;
                }
            }
            fclose(fp);
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s%s.absorption\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp,
                b"# absorption coefficient (unit = 10^6 1/m)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            let mut hbar_ineV: ::core::ffi::c_double = pow(
                10 as ::core::ffi::c_int as ::core::ffi::c_double,
                9 as ::core::ffi::c_int as ::core::ffi::c_double,
            ) / 0.65821195144f64;
            let mut speed_of_light: ::core::ffi::c_double =
                299792458 as ::core::ffi::c_int as ::core::ffi::c_double;
            fprintf(
                fp,
                b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
                0.0f64,
            );
            'port_c_scope_19174: {
                CGlobals::k = 0 as ::core::ffi::c_int;
                while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                    'port_c_scope_21133: {
                        omega = (CGlobals::k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * CGlobals::step
                            * eV2Hartree;
                        'port_c_scope_21135: {
                            CGlobals::i = 0 as ::core::ffi::c_int;
                            while CGlobals::i < CGlobals::d {
                                'port_c_scope_21195: {
                                    'port_c_scope_21196: {
                                        CGlobals::j = 0 as ::core::ffi::c_int;
                                        while CGlobals::j < CGlobals::d {
                                            'port_c_scope_21200: {
                                                CGlobals::l =
                                                    CGlobals::i * CGlobals::d + CGlobals::j;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_21243: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(
                                                            k2 * k2
                                                                + (*(*(*(*CGlobals::df_tensor.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i * (*(*(*(*CGlobals::df_tensor
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i,
                                                        );
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                    || CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_21246: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        k3 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(k2 * k2 + k3 * k3);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                }
                                                absorption_coefficient[CGlobals::l as usize] = 2
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_double
                                                    * omega
                                                    * extinction_coefficient[CGlobals::l as usize]
                                                    * hbar_ineV
                                                    / speed_of_light;
                                            }
                                            CGlobals::j += 1;
                                        }
                                    }
                                }
                                CGlobals::i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            omega,
                            absorption_coefficient[0 as ::core::ffi::c_int as usize],
                            absorption_coefficient[1 as ::core::ffi::c_int as usize],
                            absorption_coefficient[2 as ::core::ffi::c_int as usize],
                            absorption_coefficient[3 as ::core::ffi::c_int as usize],
                            absorption_coefficient[4 as ::core::ffi::c_int as usize],
                            absorption_coefficient[5 as ::core::ffi::c_int as usize],
                            absorption_coefficient[6 as ::core::ffi::c_int as usize],
                            absorption_coefficient[7 as ::core::ffi::c_int as usize],
                            absorption_coefficient[8 as ::core::ffi::c_int as usize],
                        );
                    }
                    CGlobals::k += 1;
                }
            }
            fclose(fp);
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s%s.reflection\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp,
                b"# reflection coefficient (%%)\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_19181: {
                CGlobals::i = 0 as ::core::ffi::c_int;
                while CGlobals::i < CGlobals::d {
                    'port_c_scope_20711: {
                        'port_c_scope_20712: {
                            CGlobals::j = 0 as ::core::ffi::c_int;
                            while CGlobals::j < CGlobals::d {
                                'port_c_scope_20716: {
                                    CGlobals::l = CGlobals::i * CGlobals::d + CGlobals::j;
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_20807: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k1 = sqrt(
                                                k2 * k2
                                                    + (*(*(*CGlobals::df_tensor_omega0.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i * (*(*(*CGlobals::df_tensor_omega0
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i,
                                            );
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_20810: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1 as ::core::ffi::c_int
                                                    as ::core::ffi::c_double;
                                            }
                                            k3 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i;
                                            k1 = sqrt(k2 * k2 + k3 * k3);
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    }
                                    k1 = (refractive_index[CGlobals::l as usize]
                                        - 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        * (refractive_index[CGlobals::l as usize]
                                            - 1 as ::core::ffi::c_int as ::core::ffi::c_double);
                                    k2 = (refractive_index[CGlobals::l as usize]
                                        + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        * (refractive_index[CGlobals::l as usize]
                                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double);
                                    k3 = extinction_coefficient[CGlobals::l as usize]
                                        * extinction_coefficient[CGlobals::l as usize];
                                    reflection_coefficient[CGlobals::l as usize] =
                                        100 as ::core::ffi::c_int as ::core::ffi::c_double
                                            * (k1 + k3)
                                            / (k2 + k3);
                                }
                                CGlobals::j += 1;
                            }
                        }
                    }
                    CGlobals::i += 1;
                }
            }
            fprintf(
                fp,
                b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0.0f64,
                reflection_coefficient[0 as ::core::ffi::c_int as usize],
                reflection_coefficient[1 as ::core::ffi::c_int as usize],
                reflection_coefficient[2 as ::core::ffi::c_int as usize],
                reflection_coefficient[3 as ::core::ffi::c_int as usize],
                reflection_coefficient[4 as ::core::ffi::c_int as usize],
                reflection_coefficient[5 as ::core::ffi::c_int as usize],
                reflection_coefficient[6 as ::core::ffi::c_int as usize],
                reflection_coefficient[7 as ::core::ffi::c_int as usize],
                reflection_coefficient[8 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_19183: {
                CGlobals::k = 0 as ::core::ffi::c_int;
                while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                    'port_c_scope_20174: {
                        omega = (CGlobals::k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * CGlobals::step
                            * eV2Hartree;
                        'port_c_scope_20176: {
                            CGlobals::i = 0 as ::core::ffi::c_int;
                            while CGlobals::i < CGlobals::d {
                                'port_c_scope_20236: {
                                    'port_c_scope_20237: {
                                        CGlobals::j = 0 as ::core::ffi::c_int;
                                        while CGlobals::j < CGlobals::d {
                                            'port_c_scope_20241: {
                                                CGlobals::l =
                                                    CGlobals::i * CGlobals::d + CGlobals::j;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_20332: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k1 = sqrt(
                                                            k2 * k2
                                                                + (*(*(*(*CGlobals::df_tensor.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i * (*(*(*(*CGlobals::df_tensor
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i,
                                                        );
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                    || CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_20335: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double;
                                                        }
                                                        k3 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                        k1 = sqrt(k2 * k2 + k3 * k3);
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                }
                                                k1 = (refractive_index[CGlobals::l as usize]
                                                    - 1 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double)
                                                    * (refractive_index[CGlobals::l as usize]
                                                        - 1 as ::core::ffi::c_int
                                                            as ::core::ffi::c_double);
                                                k2 = (refractive_index[CGlobals::l as usize]
                                                    + 1 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double)
                                                    * (refractive_index[CGlobals::l as usize]
                                                        + 1 as ::core::ffi::c_int
                                                            as ::core::ffi::c_double);
                                                k3 = extinction_coefficient[CGlobals::l as usize]
                                                    * extinction_coefficient[CGlobals::l as usize];
                                                reflection_coefficient[CGlobals::l as usize] = 100
                                                    as ::core::ffi::c_int
                                                    as ::core::ffi::c_double
                                                    * (k1 + k3)
                                                    / (k2 + k3);
                                            }
                                            CGlobals::j += 1;
                                        }
                                    }
                                }
                                CGlobals::i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            omega,
                            reflection_coefficient[0 as ::core::ffi::c_int as usize],
                            reflection_coefficient[1 as ::core::ffi::c_int as usize],
                            reflection_coefficient[2 as ::core::ffi::c_int as usize],
                            reflection_coefficient[3 as ::core::ffi::c_int as usize],
                            reflection_coefficient[4 as ::core::ffi::c_int as usize],
                            reflection_coefficient[5 as ::core::ffi::c_int as usize],
                            reflection_coefficient[6 as ::core::ffi::c_int as usize],
                            reflection_coefficient[7 as ::core::ffi::c_int as usize],
                            reflection_coefficient[8 as ::core::ffi::c_int as usize],
                        );
                    }
                    CGlobals::k += 1;
                }
            }
            fclose(fp);
            sprintf(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"%s%s.transmission\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut fname1 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp,
                b"# transmission coefficient (%%)\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"# index: energy-grid=1, xx=2, xy=3, xz=4, yx=5, yy=6, yz=7, zx=8, zy=9, zz=10, trace=11\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"#energy-grid(eV)     xx            xy            xz            yx            yy            yz            zx            zy            zz\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_19190: {
                CGlobals::i = 0 as ::core::ffi::c_int;
                while CGlobals::i < CGlobals::d {
                    'port_c_scope_19747: {
                        'port_c_scope_19748: {
                            CGlobals::j = 0 as ::core::ffi::c_int;
                            while CGlobals::j < CGlobals::d {
                                'port_c_scope_19752: {
                                    CGlobals::l = CGlobals::i * CGlobals::d + CGlobals::j;
                                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_19845: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1.;
                                            }
                                            k1 = sqrt(
                                                k2 * k2
                                                    + (*(*(*CGlobals::df_tensor_omega0.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i * (*(*(*CGlobals::df_tensor_omega0
                                                        .offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .i,
                                            );
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                        || CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_19848: {
                                            k2 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .r;
                                            k3 = (*(*(*CGlobals::df_tensor_omega0
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i + (*(*(*CGlobals::df_tensor_omega0
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .i;
                                            if CGlobals::i == CGlobals::j {
                                                k2 += 1.;
                                            }
                                            k1 = sqrt(k2 * k2 + k3 * k3);
                                            refractive_index[CGlobals::l as usize] =
                                                sqrt((k1 + k2) * 0.5f64);
                                            extinction_coefficient[CGlobals::l as usize] =
                                                sqrt((k1 - k2) * 0.5f64);
                                        }
                                    }
                                    k1 = (refractive_index[CGlobals::l as usize]
                                        - 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        * (refractive_index[CGlobals::l as usize]
                                            - 1 as ::core::ffi::c_int as ::core::ffi::c_double);
                                    k2 = (refractive_index[CGlobals::l as usize]
                                        + 1 as ::core::ffi::c_int as ::core::ffi::c_double)
                                        * (refractive_index[CGlobals::l as usize]
                                            + 1 as ::core::ffi::c_int as ::core::ffi::c_double);
                                    k3 = extinction_coefficient[CGlobals::l as usize]
                                        * extinction_coefficient[CGlobals::l as usize];
                                    transmission_coefficient[CGlobals::l as usize] = 100.0f64
                                        - 100 as ::core::ffi::c_int as ::core::ffi::c_double
                                            * (k1 + k3)
                                            / (k2 + k3);
                                }
                                CGlobals::j += 1;
                            }
                        }
                    }
                    CGlobals::i += 1;
                }
            }
            fprintf(
                fp,
                b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                0.0f64,
                transmission_coefficient[0 as ::core::ffi::c_int as usize],
                transmission_coefficient[1 as ::core::ffi::c_int as usize],
                transmission_coefficient[2 as ::core::ffi::c_int as usize],
                transmission_coefficient[3 as ::core::ffi::c_int as usize],
                transmission_coefficient[4 as ::core::ffi::c_int as usize],
                transmission_coefficient[5 as ::core::ffi::c_int as usize],
                transmission_coefficient[6 as ::core::ffi::c_int as usize],
                transmission_coefficient[7 as ::core::ffi::c_int as usize],
                transmission_coefficient[8 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_19192: {
                CGlobals::k = 0 as ::core::ffi::c_int;
                while CGlobals::k < CGlobals::CDDF_freq_grid_number {
                    'port_c_scope_19204: {
                        omega = (CGlobals::k + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * CGlobals::step
                            * eV2Hartree;
                        'port_c_scope_19206: {
                            CGlobals::i = 0 as ::core::ffi::c_int;
                            while CGlobals::i < CGlobals::d {
                                'port_c_scope_19269: {
                                    'port_c_scope_19270: {
                                        CGlobals::j = 0 as ::core::ffi::c_int;
                                        while CGlobals::j < CGlobals::d {
                                            'port_c_scope_19274: {
                                                CGlobals::l =
                                                    CGlobals::i * CGlobals::d + CGlobals::j;
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19372: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1.;
                                                        }
                                                        k1 = sqrt(
                                                            k2 * k2
                                                                + (*(*(*(*CGlobals::df_tensor.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i * (*(*(*(*CGlobals::df_tensor
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i,
                                                        );
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                } else if CGlobals::SpinP_switch
                                                    == 1 as ::core::ffi::c_int
                                                    || CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19375: {
                                                        k2 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                        k3 = (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i + (*(*(*(*CGlobals::df_tensor
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                        if CGlobals::i == CGlobals::j {
                                                            k2 += 1.;
                                                        }
                                                        k1 = sqrt(k2 * k2 + k3 * k3);
                                                        refractive_index[CGlobals::l as usize] =
                                                            sqrt((k1 + k2) * 0.5f64);
                                                        extinction_coefficient
                                                            [CGlobals::l as usize] =
                                                            sqrt((k1 - k2) * 0.5f64);
                                                    }
                                                }
                                                k1 = (refractive_index[CGlobals::l as usize]
                                                    - 1 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double)
                                                    * (refractive_index[CGlobals::l as usize]
                                                        - 1 as ::core::ffi::c_int
                                                            as ::core::ffi::c_double);
                                                k2 = (refractive_index[CGlobals::l as usize]
                                                    + 1 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double)
                                                    * (refractive_index[CGlobals::l as usize]
                                                        + 1 as ::core::ffi::c_int
                                                            as ::core::ffi::c_double);
                                                k3 = extinction_coefficient[CGlobals::l as usize]
                                                    * extinction_coefficient[CGlobals::l as usize];
                                                transmission_coefficient[CGlobals::l as usize] =
                                                    100.0f64
                                                        - 100 as ::core::ffi::c_int
                                                            as ::core::ffi::c_double
                                                            * (k1 + k3)
                                                            / (k2 + k3);
                                            }
                                            CGlobals::j += 1;
                                        }
                                    }
                                }
                                CGlobals::i += 1;
                            }
                        }
                        fprintf(
                            fp,
                            b" %8.5lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf  %12.7lf\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            omega,
                            transmission_coefficient[0 as ::core::ffi::c_int as usize],
                            transmission_coefficient[1 as ::core::ffi::c_int as usize],
                            transmission_coefficient[2 as ::core::ffi::c_int as usize],
                            transmission_coefficient[3 as ::core::ffi::c_int as usize],
                            transmission_coefficient[4 as ::core::ffi::c_int as usize],
                            transmission_coefficient[5 as ::core::ffi::c_int as usize],
                            transmission_coefficient[6 as ::core::ffi::c_int as usize],
                            transmission_coefficient[7 as ::core::ffi::c_int as usize],
                            transmission_coefficient[8 as ::core::ffi::c_int as usize],
                        );
                    }
                    CGlobals::k += 1;
                }
            }
            fclose(fp);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Calc_band_optical_col_1(
    mut kx: ::core::ffi::c_double,
    mut ky: ::core::ffi::c_double,
    mut kz: ::core::ffi::c_double,
    mut spin_index: ::core::ffi::c_int,
    mut n: ::core::ffi::c_int,
    mut EIGEN: *mut ::core::ffi::c_double,
    mut coeff: *mut *mut dcomplex,
    mut fd_dist: *mut ::core::ffi::c_double,
    mut ChemP: ::core::ffi::c_double,
) {
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut p1: ::core::ffi::c_double = 0.;
    let mut p5: ::core::ffi::c_double = 0.;
    let mut p2: ::core::ffi::c_double = 0.;
    let mut p3: ::core::ffi::c_double = 0.;
    let mut p4: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut dFD: ::core::ffi::c_double = 0.;
    let mut dEuv: ::core::ffi::c_double = 0.;
    let mut dEuv2: ::core::ffi::c_double = 0.;
    let mut dEuv_p_omega: ::core::ffi::c_double = 0.;
    let mut dFDdEuvdeno: ::core::ffi::c_double = 0.;
    let mut dFDdEuvdeno2: ::core::ffi::c_double = 0.;
    let mut dE_limit: ::core::ffi::c_double = 1.0E-6f64;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut o: ::core::ffi::c_int = 0;
    let mut state_m: ::core::ffi::c_int = 0;
    let mut state_n: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    CGlobals::tnos = CGlobals::CDDF_max_unoccupied_state;
    CGlobals::n0 = (CGlobals::tnos * CGlobals::tnos) as ::core::ffi::c_uint;
    let mut n1: ::core::ffi::c_uint =
        CGlobals::n0.wrapping_div(CGlobals::numprocs2 as ::core::ffi::c_uint);
    let mut n2: ::core::ffi::c_uint =
        CGlobals::n0.wrapping_rem(CGlobals::numprocs2 as ::core::ffi::c_uint);
    let vla = CGlobals::numprocs2 as usize;
    let mut n3: Vec<::core::ffi::c_uint> = ::std::vec::from_elem(0, vla);
    let vla_0 = (CGlobals::numprocs2 + 1 as ::core::ffi::c_int) as usize;
    let mut n5: Vec<::core::ffi::c_uint> = ::std::vec::from_elem(0, vla_0);
    let mut ui: ::core::ffi::c_uint = 0;
    let mut ul: ::core::ffi::c_uint = 0;
    let mut uk: ::core::ffi::c_uint = 0;
    if CGlobals::numprocs2 > 1 as ::core::ffi::c_int {
        'port_c_scope_15598: {
            'port_c_scope_15629: {
                ui = 0 as ::core::ffi::c_uint;
                while ui <= CGlobals::numprocs2 as ::core::ffi::c_uint {
                    *n5.as_mut_ptr().offset(ui as isize) = 0 as ::core::ffi::c_uint;
                    ui = ui.wrapping_add(1);
                }
            }
            'port_c_scope_15630: {
                ui = 0 as ::core::ffi::c_uint;
                while ui < CGlobals::numprocs2 as ::core::ffi::c_uint {
                    'port_c_scope_15710: {
                        *n3.as_mut_ptr().offset(ui as isize) = n1;
                        if ui < n2 {
                            let fresh10 = &raw mut *n3.as_mut_ptr().offset(ui as isize);
                            *fresh10 = (*fresh10).wrapping_add(1);
                        }
                    }
                    ui = ui.wrapping_add(1);
                }
            }
            uk = 0 as ::core::ffi::c_uint;
            ul = *n3.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize);
            *n5.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uint;
            *n5.as_mut_ptr().offset(1 as ::core::ffi::c_int as isize) = ul;
            'port_c_scope_15635: {
                ui = 0 as ::core::ffi::c_uint;
                while ui < CGlobals::n0 {
                    'port_c_scope_15639: {
                        if ui >= ul {
                            'port_c_scope_15642: {
                                uk = uk.wrapping_add(1);
                                ul = ul.wrapping_add(*n3.as_mut_ptr().offset(uk as isize));
                                *n5.as_mut_ptr()
                                    .offset(uk.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
                                    ul;
                            }
                        }
                    }
                    ui = ui.wrapping_add(1);
                }
            }
        }
    } else {
        'port_c_scope_15599: {
            *n5.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uint;
            *n5.as_mut_ptr().offset(1 as ::core::ffi::c_int as isize) = CGlobals::n0;
            *n3.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = CGlobals::n0;
        }
    }
    let vla_1 = CGlobals::atomnum as usize;
    let mut atomic_orbital_index: Vec<::core::ffi::c_int> = ::std::vec::from_elem(0, vla_1);
    *atomic_orbital_index
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    CGlobals::i = 0 as ::core::ffi::c_int;
    'port_c_scope_12800: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum {
            'port_c_scope_15552: {
                CGlobals::j = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(Gc_AN as isize) as isize);
                CGlobals::i += CGlobals::j;
                *atomic_orbital_index.as_mut_ptr().offset(Gc_AN as isize) = CGlobals::i;
            }
            Gc_AN += 1;
        }
    }
    let mut numm: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    if CGlobals::CDDF_approach == 1 as ::core::ffi::c_int {
        numm = 9 as ::core::ffi::c_int;
    }
    'port_c_scope_12803: {
        ul = *n5.as_mut_ptr().offset(CGlobals::myid2 as isize);
        while ul
            < *n5
                .as_mut_ptr()
                .offset((CGlobals::myid2 + 1 as ::core::ffi::c_int) as isize)
        {
            'port_c_scope_12807: {
                state_m =
                    ul.wrapping_div(CGlobals::tnos as ::core::ffi::c_uint) as ::core::ffi::c_int;
                state_n =
                    ul.wrapping_rem(CGlobals::tnos as ::core::ffi::c_uint) as ::core::ffi::c_int;
                let mut dfd_x_kw: ::core::ffi::c_double =
                    *fd_dist.offset(state_n as isize) - *fd_dist.offset(state_m as isize);
                if !(dfd_x_kw == 0.0f64) {
                    let mut m1: ::core::ffi::c_int = state_m + 1 as ::core::ffi::c_int;
                    let mut n1: ::core::ffi::c_int = state_n + 1 as ::core::ffi::c_int;
                    let mut MME: [::core::ffi::c_double; 6] =
                        [0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64];
                    let mut tMME: [::core::ffi::c_double; 18] = [
                        0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64,
                        0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64,
                    ];
                    'port_c_scope_12815: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_13836: {
                                tno0 = *CGlobals::Spe_Total_CNO
                                    .offset(*CGlobals::WhatSpecies.offset(Gc_AN as isize) as isize);
                                let mut o1: ::core::ffi::c_int = *atomic_orbital_index
                                    .as_mut_ptr()
                                    .offset((Gc_AN - 1 as ::core::ffi::c_int) as isize)
                                    + 1 as ::core::ffi::c_int;
                                'port_c_scope_13839: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_13843: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(
                                                *CGlobals::WhatSpecies.offset(Gh_AN as isize)
                                                    as isize,
                                            );
                                            let mut o2: ::core::ffi::c_int = *atomic_orbital_index
                                                .as_mut_ptr()
                                                .offset((Gh_AN - 1 as ::core::ffi::c_int) as isize)
                                                + 1 as ::core::ffi::c_int;
                                            Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                            l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                            kRn = (kx * l1 as ::core::ffi::c_double
                                                + ky * l2 as ::core::ffi::c_double
                                                + kz * l3 as ::core::ffi::c_double)
                                                * PIx2;
                                            let mut phase_factor: dcomplex =
                                                Complex(-sin(kRn), cos(kRn));
                                            let mut phase_factorR: [dcomplex; 3] =
                                                [dcomplex { r: 0., i: 0. }; 3];
                                            if CGlobals::CDDF_approach == 1 as ::core::ffi::c_int {
                                                'port_c_scope_15209: {
                                                    phase_factorR
                                                        [0 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                    phase_factorR
                                                        [1 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                    phase_factorR
                                                        [2 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                }
                                            }
                                            let vla_2 = numm as usize;
                                            let mut MME_x_cui_x_cuj_x_pf: Vec<dcomplex> =
                                                ::std::vec::from_elem(
                                                    dcomplex { r: 0., i: 0. },
                                                    vla_2,
                                                );
                                            'port_c_scope_13856: {
                                                CGlobals::k = 0 as ::core::ffi::c_int;
                                                while CGlobals::k < numm {
                                                    *MME_x_cui_x_cuj_x_pf
                                                        .as_mut_ptr()
                                                        .offset(CGlobals::k as isize) =
                                                        Complex(0.0f64, 0.0f64);
                                                    CGlobals::k += 1;
                                                }
                                            }
                                            'port_c_scope_13857: {
                                                CGlobals::k = 0 as ::core::ffi::c_int;
                                                while CGlobals::k < tno0 {
                                                    'port_c_scope_14167: {
                                                        let vla_3 = numm as usize;
                                                        let mut MME_x_cuj_x_pf: Vec<dcomplex> =
                                                            ::std::vec::from_elem(
                                                                dcomplex { r: 0., i: 0. },
                                                                vla_3,
                                                            );
                                                        'port_c_scope_14169: {
                                                            o = 0 as ::core::ffi::c_int;
                                                            while o < numm {
                                                                *MME_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(o as isize) =
                                                                    Complex(0.0f64, 0.0f64);
                                                                o += 1;
                                                            }
                                                        }
                                                        let mut cuj_x_pf: dcomplex =
                                                            Complex(0.0f64, 0.0f64);
                                                        let mut cuj_x_pfR: [dcomplex; 3] =
                                                            [dcomplex { r: 0., i: 0. }; 3];
                                                        if CGlobals::CDDF_approach
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_15116: {
                                                                cuj_x_pfR[0 as ::core::ffi::c_int
                                                                    as usize] =
                                                                    Complex(0.0f64, 0.0f64);
                                                                cuj_x_pfR[1 as ::core::ffi::c_int
                                                                    as usize] =
                                                                    Complex(0.0f64, 0.0f64);
                                                                cuj_x_pfR[2 as ::core::ffi::c_int
                                                                    as usize] =
                                                                    Complex(0.0f64, 0.0f64);
                                                            }
                                                        }
                                                        'port_c_scope_14172: {
                                                            o = 0 as ::core::ffi::c_int;
                                                            while o < tno1 {
                                                                'port_c_scope_14516: {
                                                                    let mut coefficient: dcomplex =
                                                                        *(*coeff.offset(
                                                                            (o2 + o) as isize,
                                                                        ))
                                                                        .offset(n1 as isize);
                                                                    cuj_x_pf = Cmul(
                                                                        coefficient,
                                                                        phase_factor,
                                                                    );
                                                                    if CGlobals::CDDF_approach
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_15002: {
                                                                            cuj_x_pfR[0 as ::core::ffi::c_int as usize] = Cmul(
                                                                            coefficient,
                                                                            phase_factorR[0 as ::core::ffi::c_int as usize],
                                                                        );
                                                                            cuj_x_pfR[1 as ::core::ffi::c_int as usize] = Cmul(
                                                                            coefficient,
                                                                            phase_factorR[1 as ::core::ffi::c_int as usize],
                                                                        );
                                                                            cuj_x_pfR[2 as ::core::ffi::c_int as usize] = Cmul(
                                                                            coefficient,
                                                                            phase_factorR[2 as ::core::ffi::c_int as usize],
                                                                        );
                                                                        }
                                                                    }
                                                                    if CGlobals::CDDF_approach
                                                                    == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_14522: {
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(0 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(0 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*(*CGlobals::MME_allorb.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(1 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(1 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*(*CGlobals::MME_allorb.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(2 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(2 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*(*CGlobals::MME_allorb.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize),
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                    }
                                                                } else if CGlobals::CDDF_approach
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_14525: {
                                                                        let mut H_matrix_element: ::core::ffi::c_double = *(*(*(*(*CGlobals::H_all
                                                                            .offset(spin_index as isize))
                                                                            .offset(Gc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(CGlobals::k as isize))
                                                                            .offset(o as isize);
                                                                        let mut S_matrix_element: ::core::ffi::c_double = *(*(*(*CGlobals::OLP_all
                                                                            .offset(Gc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(CGlobals::k as isize))
                                                                            .offset(o as isize);
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(0 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(0 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                H_matrix_element,
                                                                                cuj_x_pfR[0 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(1 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(1 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                H_matrix_element,
                                                                                cuj_x_pfR[1 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(2 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(2 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                H_matrix_element,
                                                                                cuj_x_pfR[2 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(3 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(3 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                S_matrix_element,
                                                                                cuj_x_pfR[0 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(4 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(4 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                S_matrix_element,
                                                                                cuj_x_pfR[1 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(5 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(5 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                S_matrix_element,
                                                                                cuj_x_pfR[2 as ::core::ffi::c_int as usize],
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(6 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(6 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*CGlobals::OLPpox_all.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize)
                                                                                    + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                                                        * S_matrix_element,
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(7 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(7 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*CGlobals::OLPpoy_all.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize)
                                                                                    + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                                                        * S_matrix_element,
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                        *MME_x_cuj_x_pf
                                                                            .as_mut_ptr()
                                                                            .offset(8 as ::core::ffi::c_int as isize) = Cadd(
                                                                            *MME_x_cuj_x_pf
                                                                                .as_mut_ptr()
                                                                                .offset(8 as ::core::ffi::c_int as isize),
                                                                            RCmul(
                                                                                *(*(*(*CGlobals::OLPpoz_all.offset(Gc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(CGlobals::k as isize))
                                                                                    .offset(o as isize)
                                                                                    + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                                                        * S_matrix_element,
                                                                                cuj_x_pf,
                                                                            ),
                                                                        );
                                                                    }
                                                                }
                                                                }
                                                                o += 1;
                                                            }
                                                        }
                                                        let mut conjg_lcao_coef: dcomplex = Conjg(
                                                            *(*coeff.offset(
                                                                (o1 + CGlobals::k) as isize,
                                                            ))
                                                            .offset(m1 as isize),
                                                        );
                                                        if CGlobals::CDDF_approach
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_14176: {
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                            }
                                                        } else if CGlobals::CDDF_approach
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_14179: {
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    4 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        4 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    5 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        5 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            5 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    6 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        6 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            6 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    7 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        7 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            7 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                                *MME_x_cui_x_cuj_x_pf
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    8 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Cadd(
                                                                *MME_x_cui_x_cuj_x_pf
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        8 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                Cmul(
                                                                    conjg_lcao_coef,
                                                                    *MME_x_cuj_x_pf
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            8 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                ),
                                                            );
                                                            }
                                                        }
                                                    }
                                                    CGlobals::k += 1;
                                                }
                                            }
                                            if CGlobals::CDDF_approach == 0 as ::core::ffi::c_int {
                                                'port_c_scope_13860: {
                                                    MME[0 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    MME[1 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    MME[2 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    MME[3 as ::core::ffi::c_int as usize] -=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    MME[4 as ::core::ffi::c_int as usize] -=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    MME[5 as ::core::ffi::c_int as usize] -=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                }
                                            } else if CGlobals::CDDF_approach
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_13863: {
                                                    tMME[0 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[1 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[2 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[3 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[4 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                4 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[5 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                5 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[6 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                6 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[7 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                7 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[8 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                8 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .r;
                                                    tMME[9 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[10 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[11 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[12 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[13 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                4 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[14 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                5 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[15 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                6 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[16 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                7 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                    tMME[17 as ::core::ffi::c_int as usize] +=
                                                        (*MME_x_cui_x_cuj_x_pf
                                                            .as_mut_ptr()
                                                            .offset(
                                                                8 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .i;
                                                }
                                            }
                                        }
                                        h_AN += 1;
                                    }
                                }
                            }
                            Gc_AN += 1;
                        }
                    }
                    dEuv = *EIGEN.offset(m1 as isize) - *EIGEN.offset(n1 as isize);
                    if CGlobals::CDDF_approach == 1 as ::core::ffi::c_int {
                        'port_c_scope_13577: {
                            MME[0 as ::core::ffi::c_int as usize] = tMME
                                [0 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[3 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[6 as ::core::ffi::c_int as usize];
                            MME[1 as ::core::ffi::c_int as usize] = tMME
                                [1 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[4 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[7 as ::core::ffi::c_int as usize];
                            MME[2 as ::core::ffi::c_int as usize] = tMME
                                [2 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[5 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[8 as ::core::ffi::c_int as usize];
                            MME[3 as ::core::ffi::c_int as usize] = tMME
                                [9 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[12 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[15 as ::core::ffi::c_int as usize];
                            MME[4 as ::core::ffi::c_int as usize] = tMME
                                [10 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[13 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[16 as ::core::ffi::c_int as usize];
                            MME[5 as ::core::ffi::c_int as usize] = tMME
                                [11 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[14 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[17 as ::core::ffi::c_int as usize];
                        }
                    }
                    let mut p6: [dcomplex; 9] = [dcomplex { r: 0., i: 0. }; 9];
                    p6[0 as ::core::ffi::c_int as usize] = Complex(
                        MME[0 as ::core::ffi::c_int as usize]
                            * MME[0 as ::core::ffi::c_int as usize]
                            + MME[3 as ::core::ffi::c_int as usize]
                                * MME[3 as ::core::ffi::c_int as usize],
                        0.0f64,
                    );
                    p6[1 as ::core::ffi::c_int as usize] = Complex(
                        MME[0 as ::core::ffi::c_int as usize]
                            * MME[1 as ::core::ffi::c_int as usize]
                            + MME[3 as ::core::ffi::c_int as usize]
                                * MME[4 as ::core::ffi::c_int as usize],
                        MME[3 as ::core::ffi::c_int as usize]
                            * MME[1 as ::core::ffi::c_int as usize]
                            - MME[0 as ::core::ffi::c_int as usize]
                                * MME[4 as ::core::ffi::c_int as usize],
                    );
                    p6[2 as ::core::ffi::c_int as usize] = Complex(
                        MME[0 as ::core::ffi::c_int as usize]
                            * MME[2 as ::core::ffi::c_int as usize]
                            + MME[3 as ::core::ffi::c_int as usize]
                                * MME[5 as ::core::ffi::c_int as usize],
                        MME[3 as ::core::ffi::c_int as usize]
                            * MME[2 as ::core::ffi::c_int as usize]
                            - MME[0 as ::core::ffi::c_int as usize]
                                * MME[5 as ::core::ffi::c_int as usize],
                    );
                    p6[3 as ::core::ffi::c_int as usize] = Complex(
                        p6[1 as ::core::ffi::c_int as usize].r,
                        -p6[1 as ::core::ffi::c_int as usize].i,
                    );
                    p6[4 as ::core::ffi::c_int as usize] = Complex(
                        MME[1 as ::core::ffi::c_int as usize]
                            * MME[1 as ::core::ffi::c_int as usize]
                            + MME[4 as ::core::ffi::c_int as usize]
                                * MME[4 as ::core::ffi::c_int as usize],
                        0.0f64,
                    );
                    p6[5 as ::core::ffi::c_int as usize] = Complex(
                        MME[1 as ::core::ffi::c_int as usize]
                            * MME[2 as ::core::ffi::c_int as usize]
                            + MME[4 as ::core::ffi::c_int as usize]
                                * MME[5 as ::core::ffi::c_int as usize],
                        MME[4 as ::core::ffi::c_int as usize]
                            * MME[2 as ::core::ffi::c_int as usize]
                            - MME[1 as ::core::ffi::c_int as usize]
                                * MME[5 as ::core::ffi::c_int as usize],
                    );
                    p6[6 as ::core::ffi::c_int as usize] = Complex(
                        p6[2 as ::core::ffi::c_int as usize].r,
                        -p6[2 as ::core::ffi::c_int as usize].i,
                    );
                    p6[7 as ::core::ffi::c_int as usize] = Complex(
                        p6[5 as ::core::ffi::c_int as usize].r,
                        -p6[5 as ::core::ffi::c_int as usize].i,
                    );
                    p6[8 as ::core::ffi::c_int as usize] = Complex(
                        MME[2 as ::core::ffi::c_int as usize]
                            * MME[2 as ::core::ffi::c_int as usize]
                            + MME[5 as ::core::ffi::c_int as usize]
                                * MME[5 as ::core::ffi::c_int as usize],
                        0.0f64,
                    );
                    sx = (*EIGEN.offset(m1 as isize) - ChemP) * CGlobals::Beta;
                    if (100 as ::core::ffi::c_int as ::core::ffi::c_double) < sx {
                        sx = 100.0f64;
                    }
                    k2 = exp(sx);
                    k3 = -k2 * CGlobals::Beta
                        / ((1 as ::core::ffi::c_int as ::core::ffi::c_double + k2)
                            * (1 as ::core::ffi::c_int as ::core::ffi::c_double + k2));
                    'port_c_scope_12832: {
                        CGlobals::i = 0 as ::core::ffi::c_int;
                        while CGlobals::i < CGlobals::d {
                            'port_c_scope_12836: {
                                'port_c_scope_12837: {
                                    CGlobals::j = 0 as ::core::ffi::c_int;
                                    while CGlobals::j < CGlobals::d {
                                        'port_c_scope_12841: {
                                            let mut j1: ::core::ffi::c_int =
                                                CGlobals::i * 3 as ::core::ffi::c_int + CGlobals::j;
                                            p1 = p6[j1 as usize].r * CGlobals::eta;
                                            p5 = p6[j1 as usize].i * CGlobals::eta;
                                            'port_c_scope_12845: {
                                                CGlobals::k = 0 as ::core::ffi::c_int;
                                                while CGlobals::k
                                                    < CGlobals::CDDF_freq_grid_total_number
                                                {
                                                    'port_c_scope_12849: {
                                                        omega = (CGlobals::k
                                                            + 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                            * CGlobals::step;
                                                        dEuv_p_omega = dEuv + omega;
                                                        if state_m == state_n {
                                                            'port_c_scope_13003: {
                                                                dFDdEuvdeno = -k3
                                                                    / (omega * omega
                                                                        + CGlobals::eta2);
                                                                dFDdEuvdeno2 = dFDdEuvdeno / omega;
                                                            }
                                                        } else if fabs(dEuv) < dE_limit {
                                                            'port_c_scope_13006: {
                                                                dFDdEuvdeno = k3
                                                                    / (omega * omega
                                                                        + CGlobals::eta2);
                                                                dFDdEuvdeno2 = dFDdEuvdeno / omega;
                                                            }
                                                        } else {
                                                            'port_c_scope_13007: {
                                                                dFDdEuvdeno = dfd_x_kw
                                                                    / (dEuv
                                                                        * (dEuv_p_omega
                                                                            * dEuv_p_omega
                                                                            + CGlobals::eta2));
                                                                dFDdEuvdeno2 = dFDdEuvdeno / dEuv;
                                                            }
                                                        }
                                                        p3 = p1 - p6[j1 as usize].i * dEuv_p_omega;
                                                        p4 = p6[j1 as usize].r * dEuv_p_omega + p5;
                                                        (*(*(*(*CGlobals::cd_tensor
                                                            .offset(spin_index as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r += dFDdEuvdeno * p3;
                                                        (*(*(*(*CGlobals::cd_tensor
                                                            .offset(spin_index as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i += dFDdEuvdeno * p4;
                                                        (*(*(*(*CGlobals::df_tensor
                                                            .offset(spin_index as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r += dFDdEuvdeno2 * p4;
                                                        (*(*(*(*CGlobals::df_tensor
                                                            .offset(spin_index as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i -= dFDdEuvdeno2 * p3;
                                                    }
                                                    CGlobals::k += 1;
                                                }
                                            }
                                        }
                                        CGlobals::j += 1;
                                    }
                                }
                            }
                            CGlobals::i += 1;
                        }
                    }
                }
            }
            ul = ul.wrapping_add(1);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Calc_band_optical_noncol_1(
    mut kx: ::core::ffi::c_double,
    mut ky: ::core::ffi::c_double,
    mut kz: ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
    mut EIGEN: *mut ::core::ffi::c_double,
    mut LCAO: *mut *mut dcomplex,
    mut fd_dist: *mut ::core::ffi::c_double,
    mut ChemP: ::core::ffi::c_double,
) {
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut omega: ::core::ffi::c_double = 0.;
    let mut p1: ::core::ffi::c_double = 0.;
    let mut p5: ::core::ffi::c_double = 0.;
    let mut p2: ::core::ffi::c_double = 0.;
    let mut p3: ::core::ffi::c_double = 0.;
    let mut p4: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut dFD: ::core::ffi::c_double = 0.;
    let mut dEuv: ::core::ffi::c_double = 0.;
    let mut dEuv_p_omega: ::core::ffi::c_double = 0.;
    let mut dFDdEuvdeno: ::core::ffi::c_double = 0.;
    let mut dFDdEuvdeno2: ::core::ffi::c_double = 0.;
    let mut dE_limit: ::core::ffi::c_double = 1.0E-6f64;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut o: ::core::ffi::c_int = 0;
    let mut sp: ::core::ffi::c_int = 0;
    let mut state_m: ::core::ffi::c_int = 0;
    let mut state_n: ::core::ffi::c_int = 0;
    let mut total_number_of_orbitals: ::core::ffi::c_int =
        (n as ::core::ffi::c_double * 0.5f64) as ::core::ffi::c_int;
    CGlobals::tnos = CGlobals::CDDF_max_unoccupied_state;
    CGlobals::n0 = (CGlobals::tnos * CGlobals::tnos) as ::core::ffi::c_uint;
    let mut n1: ::core::ffi::c_uint =
        CGlobals::n0.wrapping_div(CGlobals::numprocs2 as ::core::ffi::c_uint);
    let mut n2: ::core::ffi::c_uint =
        CGlobals::n0.wrapping_rem(CGlobals::numprocs2 as ::core::ffi::c_uint);
    let vla = CGlobals::numprocs2 as usize;
    let mut n3: Vec<::core::ffi::c_uint> = ::std::vec::from_elem(0, vla);
    let vla_0 = (CGlobals::numprocs2 + 1 as ::core::ffi::c_int) as usize;
    let mut n5: Vec<::core::ffi::c_uint> = ::std::vec::from_elem(0, vla_0);
    let mut ui: ::core::ffi::c_uint = 0;
    let mut ul: ::core::ffi::c_uint = 0;
    let mut uk: ::core::ffi::c_uint = 0;
    if CGlobals::numprocs2 > 1 as ::core::ffi::c_int {
        'port_c_scope_18601: {
            'port_c_scope_18631: {
                ui = 0 as ::core::ffi::c_uint;
                while ui <= CGlobals::numprocs2 as ::core::ffi::c_uint {
                    *n5.as_mut_ptr().offset(ui as isize) = 0 as ::core::ffi::c_uint;
                    ui = ui.wrapping_add(1);
                }
            }
            'port_c_scope_18632: {
                ui = 0 as ::core::ffi::c_uint;
                while ui < CGlobals::numprocs2 as ::core::ffi::c_uint {
                    'port_c_scope_18712: {
                        *n3.as_mut_ptr().offset(ui as isize) = n1;
                        if ui < n2 {
                            let fresh11 = &raw mut *n3.as_mut_ptr().offset(ui as isize);
                            *fresh11 = (*fresh11).wrapping_add(1);
                        }
                    }
                    ui = ui.wrapping_add(1);
                }
            }
            uk = 0 as ::core::ffi::c_uint;
            ul = *n3.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize);
            *n5.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uint;
            *n5.as_mut_ptr().offset(1 as ::core::ffi::c_int as isize) = ul;
            'port_c_scope_18637: {
                ui = 0 as ::core::ffi::c_uint;
                while ui < CGlobals::n0 {
                    'port_c_scope_18641: {
                        if ui >= ul {
                            'port_c_scope_18644: {
                                uk = uk.wrapping_add(1);
                                ul = ul.wrapping_add(*n3.as_mut_ptr().offset(uk as isize));
                                *n5.as_mut_ptr()
                                    .offset(uk.wrapping_add(1 as ::core::ffi::c_uint) as isize) =
                                    ul;
                            }
                        }
                    }
                    ui = ui.wrapping_add(1);
                }
            }
        }
    } else {
        'port_c_scope_18602: {
            *n5.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_uint;
            *n5.as_mut_ptr().offset(1 as ::core::ffi::c_int as isize) = CGlobals::n0;
            *n3.as_mut_ptr().offset(0 as ::core::ffi::c_int as isize) = CGlobals::n0;
        }
    }
    let vla_1 = 2 as ::core::ffi::c_int as usize;
    let vla_2 = CGlobals::atomnum as usize;
    let mut atomic_orbital_index: Vec<::core::ffi::c_int> = ::std::vec::from_elem(0, vla_1 * vla_2);
    *atomic_orbital_index
        .as_mut_ptr()
        .offset(0 as ::core::ffi::c_int as isize * vla_2 as isize)
        .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    *atomic_orbital_index
        .as_mut_ptr()
        .offset(1 as ::core::ffi::c_int as isize * vla_2 as isize)
        .offset(0 as ::core::ffi::c_int as isize) = total_number_of_orbitals;
    CGlobals::i = 0 as ::core::ffi::c_int;
    'port_c_scope_15822: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN < CGlobals::atomnum {
            'port_c_scope_18517: {
                CGlobals::j = *CGlobals::Spe_Total_CNO
                    .offset(*CGlobals::WhatSpecies.offset(Gc_AN as isize) as isize);
                CGlobals::i += CGlobals::j;
                *atomic_orbital_index
                    .as_mut_ptr()
                    .offset(0 as ::core::ffi::c_int as isize * vla_2 as isize)
                    .offset(Gc_AN as isize) = CGlobals::i;
                *atomic_orbital_index
                    .as_mut_ptr()
                    .offset(1 as ::core::ffi::c_int as isize * vla_2 as isize)
                    .offset(Gc_AN as isize) = CGlobals::i + total_number_of_orbitals;
            }
            Gc_AN += 1;
        }
    }
    let mut MME_x_cuj_x_pf: [dcomplex; 9] = [dcomplex { r: 0., i: 0. }; 9];
    let mut MME_x_cui_x_cuj_x_pf: [dcomplex; 9] = [dcomplex { r: 0., i: 0. }; 9];
    let mut cuj_x_pf: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cuj_x_pfR: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    let mut conjg_lcao_coef: dcomplex = dcomplex { r: 0., i: 0. };
    let mut p6: [dcomplex; 9] = [dcomplex { r: 0., i: 0. }; 9];
    let mut phase_factor: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase_factorR: [dcomplex; 3] = [dcomplex { r: 0., i: 0. }; 3];
    'port_c_scope_15824: {
        sp = 0 as ::core::ffi::c_int;
        while sp < CGlobals::total_spins {
            'port_c_scope_15828: {
                let mut sp1: ::core::ffi::c_int = 0;
                let mut sp2: ::core::ffi::c_int = 0;
                if sp == 0 as ::core::ffi::c_int {
                    'port_c_scope_18452: {
                        sp1 = 0 as ::core::ffi::c_int;
                        sp2 = 0 as ::core::ffi::c_int;
                    }
                } else if sp == 1 as ::core::ffi::c_int {
                    'port_c_scope_18455: {
                        sp1 = 1 as ::core::ffi::c_int;
                        sp2 = 1 as ::core::ffi::c_int;
                    }
                } else if sp == 2 as ::core::ffi::c_int {
                    'port_c_scope_18458: {
                        sp1 = 0 as ::core::ffi::c_int;
                        sp2 = 1 as ::core::ffi::c_int;
                    }
                } else if sp == 3 as ::core::ffi::c_int {
                    'port_c_scope_18461: {
                        sp1 = 1 as ::core::ffi::c_int;
                        sp2 = 0 as ::core::ffi::c_int;
                    }
                }
                'port_c_scope_15831: {
                    ul = *n5.as_mut_ptr().offset(CGlobals::myid2 as isize);
                    while ul
                        < *n5
                            .as_mut_ptr()
                            .offset((CGlobals::myid2 + 1 as ::core::ffi::c_int) as isize)
                    {
                        'port_c_scope_15835: {
                            state_m = ul.wrapping_div(CGlobals::tnos as ::core::ffi::c_uint)
                                as ::core::ffi::c_int;
                            state_n = ul.wrapping_rem(CGlobals::tnos as ::core::ffi::c_uint)
                                as ::core::ffi::c_int;
                            let mut dfd_x_kw: ::core::ffi::c_double = *fd_dist
                                .offset(state_n as isize)
                                - *fd_dist.offset(state_m as isize);
                            let mut m1: ::core::ffi::c_int = state_m + 1 as ::core::ffi::c_int;
                            let mut MME: [::core::ffi::c_double; 6] =
                                [0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64];
                            let mut tMME: [::core::ffi::c_double; 18] = [
                                0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64,
                                0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64,
                                0.0f64, 0.0f64,
                            ];
                            'port_c_scope_15842: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_16849: {
                                        let mut o1: ::core::ffi::c_int = *atomic_orbital_index
                                            .as_mut_ptr()
                                            .offset(sp1 as isize * vla_2 as isize)
                                            .offset((Gc_AN - 1 as ::core::ffi::c_int) as isize);
                                        'port_c_scope_16851: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_16855: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    let mut o2: ::core::ffi::c_int =
                                                        *atomic_orbital_index
                                                            .as_mut_ptr()
                                                            .offset(sp2 as isize * vla_2 as isize)
                                                            .offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                    Rn = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    kRn = kx * l1 as ::core::ffi::c_double
                                                        + ky * l2 as ::core::ffi::c_double
                                                        + kz * l3 as ::core::ffi::c_double;
                                                    phase_factor =
                                                        Complex(cos(PIx2 * kRn), sin(PIx2 * kRn));
                                                    phase_factorR
                                                        [0 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [1 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                    phase_factorR
                                                        [1 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [2 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                    phase_factorR
                                                        [2 as ::core::ffi::c_int as usize] = RCmul(
                                                        l1 as ::core::ffi::c_double
                                                            * CGlobals::tv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            + l2 as ::core::ffi::c_double
                                                                * CGlobals::tv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize]
                                                            + l3 as ::core::ffi::c_double
                                                                * CGlobals::tv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [3 as ::core::ffi::c_int
                                                                        as usize],
                                                        phase_factor,
                                                    );
                                                    'port_c_scope_16867: {
                                                        CGlobals::k = 0 as ::core::ffi::c_int;
                                                        while CGlobals::k < 9 as ::core::ffi::c_int
                                                        {
                                                            MME_x_cui_x_cuj_x_pf
                                                                [CGlobals::k as usize] =
                                                                Complex(0.0f64, 0.0f64);
                                                            CGlobals::k += 1;
                                                        }
                                                    }
                                                    'port_c_scope_16868: {
                                                        CGlobals::k = 0 as ::core::ffi::c_int;
                                                        while CGlobals::k
                                                            < *CGlobals::Spe_Total_CNO.offset(
                                                                *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize)
                                                                    as isize,
                                                            )
                                                        {
                                                            'port_c_scope_17089: {
                                                                'port_c_scope_17090: {
                                                                    o = 0 as ::core::ffi::c_int;
                                                                    while o < 9
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        MME_x_cuj_x_pf
                                                                            [o as usize] =
                                                                            Complex(0.0f64, 0.0f64);
                                                                        o += 1;
                                                                    }
                                                                }
                                                                cuj_x_pf = Complex(0.0f64, 0.0f64);
                                                                'port_c_scope_17092: {
                                                                    o = 0 as ::core::ffi::c_int;
                                                                    while o < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        cuj_x_pfR[o as usize] =
                                                                            Complex(0.0f64, 0.0f64);
                                                                        o += 1;
                                                                    }
                                                                }
                                                                conjg_lcao_coef = Conjg(
                                                                    *(*LCAO
                                                                        .offset(state_m as isize))
                                                                    .offset(
                                                                        (o1 + CGlobals::k) as isize,
                                                                    ),
                                                                );
                                                                'port_c_scope_17094: {
                                                                    o = 0 as ::core::ffi::c_int;
                                                                    while o
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                )
                                                                                as isize,
                                                                        )
                                                                    {
                                                                        'port_c_scope_17316: {
                                                                            let mut coeff: dcomplex = *(*LCAO.offset(state_n as isize))
                                                                                .offset((o2 + o) as isize);
                                                                            cuj_x_pf = Cmul(
                                                                                coeff,
                                                                                phase_factor,
                                                                            );
                                                                            cuj_x_pfR[0 as ::core::ffi::c_int as usize] = Cmul(
                                                                                coeff,
                                                                                phase_factorR[0 as ::core::ffi::c_int as usize],
                                                                            );
                                                                            cuj_x_pfR[1 as ::core::ffi::c_int as usize] = Cmul(
                                                                                coeff,
                                                                                phase_factorR[1 as ::core::ffi::c_int as usize],
                                                                            );
                                                                            cuj_x_pfR[2 as ::core::ffi::c_int as usize] = Cmul(
                                                                                coeff,
                                                                                phase_factorR[2 as ::core::ffi::c_int as usize],
                                                                            );
                                                                            let mut H_matrix_element: dcomplex = Complex(
                                                                                0.0f64,
                                                                                0.0f64,
                                                                            );
                                                                            if sp == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_17650: {
                                                                                    H_matrix_element = Complex(
                                                                                        *(*(*(*(*CGlobals::H_all.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize),
                                                                                        *(*(*(*(*CGlobals::iH_all.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize),
                                                                                    );
                                                                                }
                                                                            } else if sp == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_17653: {
                                                                                    H_matrix_element = Complex(
                                                                                        *(*(*(*(*CGlobals::H_all.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize),
                                                                                        *(*(*(*(*CGlobals::iH_all.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize),
                                                                                    );
                                                                                }
                                                                            } else if sp == 2 as ::core::ffi::c_int {
                                                                                'port_c_scope_17656: {
                                                                                    H_matrix_element = Complex(
                                                                                        *(*(*(*(*CGlobals::H_all.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize),
                                                                                        *(*(*(*(*CGlobals::H_all.offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(Gc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(CGlobals::k as isize))
                                                                                            .offset(o as isize)
                                                                                            + *(*(*(*(*CGlobals::iH_all.offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(Gc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(CGlobals::k as isize))
                                                                                                .offset(o as isize),
                                                                                    );
                                                                                }
                                                                            } else if sp == 3 as ::core::ffi::c_int {
                                                                                'port_c_scope_17659: {
                                                                                    H_matrix_element = Conjg(
                                                                                        Complex(
                                                                                            *(*(*(*(*CGlobals::H_all.offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(Gc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(CGlobals::k as isize))
                                                                                                .offset(o as isize),
                                                                                            *(*(*(*(*CGlobals::H_all.offset(3 as ::core::ffi::c_int as isize))
                                                                                                .offset(Gc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(CGlobals::k as isize))
                                                                                                .offset(o as isize)
                                                                                                + *(*(*(*(*CGlobals::iH_all.offset(2 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Gc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(CGlobals::k as isize))
                                                                                                    .offset(o as isize),
                                                                                        ),
                                                                                    );
                                                                                }
                                                                            }
                                                                            let mut S_matrix_element: ::core::ffi::c_double = *(*(*(*CGlobals::OLP_all
                                                                                .offset(Gc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(CGlobals::k as isize))
                                                                                .offset(o as isize);
                                                                            MME_x_cuj_x_pf[0 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[0 as ::core::ffi::c_int as usize],
                                                                                Cmul(
                                                                                    H_matrix_element,
                                                                                    cuj_x_pfR[0 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[1 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[1 as ::core::ffi::c_int as usize],
                                                                                Cmul(
                                                                                    H_matrix_element,
                                                                                    cuj_x_pfR[1 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[2 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[2 as ::core::ffi::c_int as usize],
                                                                                Cmul(
                                                                                    H_matrix_element,
                                                                                    cuj_x_pfR[2 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[3 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[3 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    S_matrix_element,
                                                                                    cuj_x_pfR[0 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[4 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[4 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    S_matrix_element,
                                                                                    cuj_x_pfR[1 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[5 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[5 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    S_matrix_element,
                                                                                    cuj_x_pfR[2 as ::core::ffi::c_int as usize],
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[6 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[6 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    *(*(*(*CGlobals::OLPpox_all.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(CGlobals::k as isize))
                                                                                        .offset(o as isize)
                                                                                        + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize)
                                                                                            * S_matrix_element,
                                                                                    cuj_x_pf,
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[7 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[7 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    *(*(*(*CGlobals::OLPpoy_all.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(CGlobals::k as isize))
                                                                                        .offset(o as isize)
                                                                                        + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize)
                                                                                            * S_matrix_element,
                                                                                    cuj_x_pf,
                                                                                ),
                                                                            );
                                                                            MME_x_cuj_x_pf[8 as ::core::ffi::c_int as usize] = Cadd(
                                                                                MME_x_cuj_x_pf[8 as ::core::ffi::c_int as usize],
                                                                                RCmul(
                                                                                    *(*(*(*CGlobals::OLPpoz_all.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(CGlobals::k as isize))
                                                                                        .offset(o as isize)
                                                                                        + *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize)
                                                                                            * S_matrix_element,
                                                                                    cuj_x_pf,
                                                                                ),
                                                                            );
                                                                        }
                                                                        o += 1;
                                                                    }
                                                                }
                                                                MME_x_cui_x_cuj_x_pf[0
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[0
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[0
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[1
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[1
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[1
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[2
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[2
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[2
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[3
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[3
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[3
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[4
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[4
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[4
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[5
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[5
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[5
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[6
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[6
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[6
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[7
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[7
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[7
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                                MME_x_cui_x_cuj_x_pf[8
                                                                    as ::core::ffi::c_int
                                                                    as usize] = Cadd(
                                                                    MME_x_cui_x_cuj_x_pf[8
                                                                        as ::core::ffi::c_int
                                                                        as usize],
                                                                    Cmul(
                                                                        conjg_lcao_coef,
                                                                        MME_x_cuj_x_pf[8
                                                                            as ::core::ffi::c_int
                                                                            as usize],
                                                                    ),
                                                                );
                                                            }
                                                            CGlobals::k += 1;
                                                        }
                                                    }
                                                    tMME[0 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [0 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[1 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [1 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[2 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [2 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[3 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [3 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[4 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [4 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[5 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [5 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[6 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [6 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[7 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [7 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[8 as ::core::ffi::c_int as usize] +=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [8 as ::core::ffi::c_int as usize]
                                                            .i;
                                                    tMME[9 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [0 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[10 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [1 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[11 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [2 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[12 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [3 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[13 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [4 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[14 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [5 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[15 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [6 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[16 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [7 as ::core::ffi::c_int as usize]
                                                            .r;
                                                    tMME[17 as ::core::ffi::c_int as usize] -=
                                                        MME_x_cui_x_cuj_x_pf
                                                            [8 as ::core::ffi::c_int as usize]
                                                            .r;
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            dEuv = *EIGEN.offset(m1 as isize)
                                - *EIGEN.offset((state_n + 1 as ::core::ffi::c_int) as isize);
                            MME[0 as ::core::ffi::c_int as usize] = tMME
                                [0 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[3 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[6 as ::core::ffi::c_int as usize];
                            MME[1 as ::core::ffi::c_int as usize] = tMME
                                [1 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[4 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[7 as ::core::ffi::c_int as usize];
                            MME[2 as ::core::ffi::c_int as usize] = tMME
                                [2 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[5 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[8 as ::core::ffi::c_int as usize];
                            MME[3 as ::core::ffi::c_int as usize] = tMME
                                [9 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[12 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[15 as ::core::ffi::c_int as usize];
                            MME[4 as ::core::ffi::c_int as usize] = tMME
                                [10 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[13 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[16 as ::core::ffi::c_int as usize];
                            MME[5 as ::core::ffi::c_int as usize] = tMME
                                [11 as ::core::ffi::c_int as usize]
                                - *EIGEN.offset(m1 as isize)
                                    * tMME[14 as ::core::ffi::c_int as usize]
                                + dEuv * tMME[17 as ::core::ffi::c_int as usize];
                            p6[0 as ::core::ffi::c_int as usize] = Complex(
                                MME[0 as ::core::ffi::c_int as usize]
                                    * MME[0 as ::core::ffi::c_int as usize]
                                    + MME[3 as ::core::ffi::c_int as usize]
                                        * MME[3 as ::core::ffi::c_int as usize],
                                0.0f64,
                            );
                            p6[1 as ::core::ffi::c_int as usize] = Complex(
                                MME[0 as ::core::ffi::c_int as usize]
                                    * MME[1 as ::core::ffi::c_int as usize]
                                    + MME[3 as ::core::ffi::c_int as usize]
                                        * MME[4 as ::core::ffi::c_int as usize],
                                MME[3 as ::core::ffi::c_int as usize]
                                    * MME[1 as ::core::ffi::c_int as usize]
                                    - MME[0 as ::core::ffi::c_int as usize]
                                        * MME[4 as ::core::ffi::c_int as usize],
                            );
                            p6[2 as ::core::ffi::c_int as usize] = Complex(
                                MME[0 as ::core::ffi::c_int as usize]
                                    * MME[2 as ::core::ffi::c_int as usize]
                                    + MME[3 as ::core::ffi::c_int as usize]
                                        * MME[5 as ::core::ffi::c_int as usize],
                                MME[3 as ::core::ffi::c_int as usize]
                                    * MME[2 as ::core::ffi::c_int as usize]
                                    - MME[0 as ::core::ffi::c_int as usize]
                                        * MME[5 as ::core::ffi::c_int as usize],
                            );
                            p6[3 as ::core::ffi::c_int as usize] = Complex(
                                p6[1 as ::core::ffi::c_int as usize].r,
                                -p6[1 as ::core::ffi::c_int as usize].i,
                            );
                            p6[4 as ::core::ffi::c_int as usize] = Complex(
                                MME[1 as ::core::ffi::c_int as usize]
                                    * MME[1 as ::core::ffi::c_int as usize]
                                    + MME[4 as ::core::ffi::c_int as usize]
                                        * MME[4 as ::core::ffi::c_int as usize],
                                0.0f64,
                            );
                            p6[5 as ::core::ffi::c_int as usize] = Complex(
                                MME[1 as ::core::ffi::c_int as usize]
                                    * MME[2 as ::core::ffi::c_int as usize]
                                    + MME[4 as ::core::ffi::c_int as usize]
                                        * MME[5 as ::core::ffi::c_int as usize],
                                MME[4 as ::core::ffi::c_int as usize]
                                    * MME[2 as ::core::ffi::c_int as usize]
                                    - MME[1 as ::core::ffi::c_int as usize]
                                        * MME[5 as ::core::ffi::c_int as usize],
                            );
                            p6[6 as ::core::ffi::c_int as usize] = Complex(
                                p6[2 as ::core::ffi::c_int as usize].r,
                                -p6[2 as ::core::ffi::c_int as usize].i,
                            );
                            p6[7 as ::core::ffi::c_int as usize] = Complex(
                                p6[5 as ::core::ffi::c_int as usize].r,
                                -p6[5 as ::core::ffi::c_int as usize].i,
                            );
                            p6[8 as ::core::ffi::c_int as usize] = Complex(
                                MME[2 as ::core::ffi::c_int as usize]
                                    * MME[2 as ::core::ffi::c_int as usize]
                                    + MME[5 as ::core::ffi::c_int as usize]
                                        * MME[5 as ::core::ffi::c_int as usize],
                                0.0f64,
                            );
                            sx = (*EIGEN.offset(m1 as isize) - ChemP) * CGlobals::Beta;
                            if 100.0f64 < sx {
                                sx = 100.0f64;
                            }
                            k2 = exp(sx);
                            k3 = -k2 * CGlobals::Beta
                                / ((1 as ::core::ffi::c_int as ::core::ffi::c_double + k2)
                                    * (1 as ::core::ffi::c_int as ::core::ffi::c_double + k2));
                            'port_c_scope_15863: {
                                CGlobals::i = 0 as ::core::ffi::c_int;
                                while CGlobals::i < CGlobals::d {
                                    'port_c_scope_15867: {
                                        'port_c_scope_15868: {
                                            CGlobals::j = 0 as ::core::ffi::c_int;
                                            while CGlobals::j < CGlobals::d {
                                                'port_c_scope_15872: {
                                                    let mut j1: ::core::ffi::c_int = CGlobals::i
                                                        * 3 as ::core::ffi::c_int
                                                        + CGlobals::j;
                                                    p1 = p6[j1 as usize].r * CGlobals::eta;
                                                    p5 = p6[j1 as usize].i * CGlobals::eta;
                                                    'port_c_scope_15876: {
                                                        CGlobals::k = 0 as ::core::ffi::c_int;
                                                        while CGlobals::k
                                                            < CGlobals::CDDF_freq_grid_total_number
                                                        {
                                                            'port_c_scope_15880: {
                                                                omega = (CGlobals::k
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_double
                                                                    * CGlobals::step;
                                                                dEuv_p_omega = dEuv + omega;
                                                                if state_m == state_n {
                                                                    'port_c_scope_16034: {
                                                                        dFDdEuvdeno = -k3
                                                                            / (omega * omega
                                                                                + CGlobals::eta2);
                                                                        dFDdEuvdeno2 =
                                                                            dFDdEuvdeno / omega;
                                                                    }
                                                                } else if fabs(dEuv) < dE_limit {
                                                                    'port_c_scope_16037: {
                                                                        dFDdEuvdeno = k3
                                                                            / (omega * omega
                                                                                + CGlobals::eta2);
                                                                        dFDdEuvdeno2 =
                                                                            dFDdEuvdeno / omega;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_16038: {
                                                                        dFDdEuvdeno = dfd_x_kw
                                                                            / (dEuv
                                                                                * (dEuv_p_omega
                                                                                    * dEuv_p_omega
                                                                                    + CGlobals::eta2));
                                                                        dFDdEuvdeno2 =
                                                                            dFDdEuvdeno / dEuv;
                                                                    }
                                                                }
                                                                p3 = p1
                                                                    - p6[j1 as usize].i
                                                                        * dEuv_p_omega;
                                                                p4 = p6[j1 as usize].r
                                                                    * dEuv_p_omega
                                                                    + p5;
                                                                (*(*(*(*CGlobals::cd_tensor
                                                                    .offset(sp as isize))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .r += dFDdEuvdeno * p3;
                                                                (*(*(*(*CGlobals::cd_tensor
                                                                    .offset(sp as isize))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i += dFDdEuvdeno * p4;
                                                                (*(*(*(*CGlobals::df_tensor
                                                                    .offset(sp as isize))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .r += dFDdEuvdeno2 * p4;
                                                                (*(*(*(*CGlobals::df_tensor
                                                                    .offset(sp as isize))
                                                                .offset(CGlobals::i as isize))
                                                                .offset(CGlobals::j as isize))
                                                                .offset(CGlobals::k as isize))
                                                                .i -= dFDdEuvdeno2 * p3;
                                                            }
                                                            CGlobals::k += 1;
                                                        }
                                                    }
                                                }
                                                CGlobals::j += 1;
                                            }
                                        }
                                    }
                                    CGlobals::i += 1;
                                }
                            }
                        }
                        ul = ul.wrapping_add(1);
                    }
                }
            }
            sp += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Calc_optical_col_2(
    mut n: ::core::ffi::c_int,
    mut sum_weights: ::core::ffi::c_double,
) {
    Free_optical_1();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut sp: ::core::ffi::c_int = 0;
    let mut o: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    let mut q2: ::core::ffi::c_double =
        CGlobals::conductivity_unit / (CGlobals::Cell_Volume * sum_weights);
    let mut q: ::core::ffi::c_double = q2 / CGlobals::dielectricless_unit;
    let mut collected_temp_tensor: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::CDDF_freq_grid_total_number * 4 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    let mut temp_tensor: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::CDDF_freq_grid_total_number * 4 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    CGlobals::l = 2 as ::core::ffi::c_int * CGlobals::CDDF_freq_grid_total_number;
    o = CGlobals::l + CGlobals::CDDF_freq_grid_total_number;
    'port_c_scope_18813: {
        sp = 0 as ::core::ffi::c_int;
        while sp < CGlobals::total_spins {
            'port_c_scope_30261: {
                'port_c_scope_30262: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_30266: {
                            'port_c_scope_30267: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    'port_c_scope_30271: {
                                        'port_c_scope_30272: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                'port_c_scope_30625: {
                                                    (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r *= q2;
                                                    (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i *= q2;
                                                    (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r *= q;
                                                    (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i *= q;
                                                    *collected_temp_tensor
                                                        .offset(CGlobals::k as isize) = 0.0f64;
                                                    *collected_temp_tensor.offset(
                                                        (CGlobals::CDDF_freq_grid_total_number
                                                            + CGlobals::k)
                                                            as isize,
                                                    ) = 0.0f64;
                                                    *collected_temp_tensor.offset(
                                                        (CGlobals::l + CGlobals::k) as isize,
                                                    ) = 0.0f64;
                                                    *collected_temp_tensor
                                                        .offset((o + CGlobals::k) as isize) =
                                                        0.0f64;
                                                    *temp_tensor.offset(CGlobals::k as isize) =
                                                        (*(*(*(*CGlobals::cd_tensor
                                                            .offset(sp as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                    *temp_tensor.offset(
                                                        (CGlobals::CDDF_freq_grid_total_number
                                                            + CGlobals::k)
                                                            as isize,
                                                    ) = (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i;
                                                    *temp_tensor.offset(
                                                        (CGlobals::l + CGlobals::k) as isize,
                                                    ) = (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r;
                                                    *temp_tensor
                                                        .offset((o + CGlobals::k) as isize) =
                                                        (*(*(*(*CGlobals::df_tensor
                                                            .offset(sp as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                }
                                                CGlobals::k += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            temp_tensor as *const ::core::ffi::c_void,
                                            collected_temp_tensor as *mut ::core::ffi::c_void,
                                            CGlobals::CDDF_freq_grid_total_number
                                                * 4 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            &raw mut CGlobals::ompi_mpi_op_sum
                                                as *mut ::core::ffi::c_void
                                                as MPI_Op,
                                            0 as ::core::ffi::c_int,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        'port_c_scope_30274: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                'port_c_scope_30499: {
                                                    *(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize) = Complex(
                                                        *collected_temp_tensor
                                                            .offset(CGlobals::k as isize),
                                                        *collected_temp_tensor.offset(
                                                            (CGlobals::CDDF_freq_grid_total_number
                                                                + CGlobals::k)
                                                                as isize,
                                                        ),
                                                    );
                                                    *(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize) = Complex(
                                                        *collected_temp_tensor.offset(
                                                            (CGlobals::l + CGlobals::k) as isize,
                                                        ),
                                                        *collected_temp_tensor
                                                            .offset((o + CGlobals::k) as isize),
                                                    );
                                                }
                                                CGlobals::k += 1;
                                            }
                                        }
                                        (*(*(*CGlobals::cd_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .r = 2.0f64
                                            * (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r
                                            - (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .r;
                                        (*(*(*CGlobals::cd_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .i = 2.0f64
                                            * (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .i
                                            - (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .i;
                                        (*(*(*CGlobals::df_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .r = 2.0f64
                                            * (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r
                                            - (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .r;
                                        (*(*(*CGlobals::df_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .i = 2.0f64
                                            * (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .i
                                            - (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .i;
                                    }
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            sp += 1;
        }
    }
    free(collected_temp_tensor as *mut ::core::ffi::c_void);
    free(temp_tensor as *mut ::core::ffi::c_void);
    if myid == Host_ID {
        Print_optical(
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    Free_optical_2(n);
}
#[no_mangle]
pub unsafe extern "C" fn Calc_optical_noncol_2(
    mut n: ::core::ffi::c_int,
    mut sum_weights: ::core::ffi::c_double,
) {
    Free_optical_1();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut sp: ::core::ffi::c_int = 0;
    let mut o: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    let mut q2: ::core::ffi::c_double =
        CGlobals::conductivity_unit / (CGlobals::Cell_Volume * sum_weights);
    let mut q: ::core::ffi::c_double = q2 / CGlobals::dielectricless_unit;
    let mut collected_temp_tensor: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::CDDF_freq_grid_total_number * 4 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    let mut temp_tensor: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::CDDF_freq_grid_total_number * 4 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    CGlobals::l = 2 as ::core::ffi::c_int * CGlobals::CDDF_freq_grid_total_number;
    o = CGlobals::l + CGlobals::CDDF_freq_grid_total_number;
    'port_c_scope_31147: {
        sp = 0 as ::core::ffi::c_int;
        while sp < CGlobals::total_spins {
            'port_c_scope_31210: {
                'port_c_scope_31211: {
                    CGlobals::i = 0 as ::core::ffi::c_int;
                    while CGlobals::i < CGlobals::d {
                        'port_c_scope_31215: {
                            'port_c_scope_31216: {
                                CGlobals::j = 0 as ::core::ffi::c_int;
                                while CGlobals::j < CGlobals::d {
                                    'port_c_scope_31220: {
                                        'port_c_scope_31221: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                'port_c_scope_31568: {
                                                    (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r *= q2;
                                                    (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i *= q2;
                                                    (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r *= q;
                                                    (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i *= q;
                                                    *collected_temp_tensor
                                                        .offset(CGlobals::k as isize) = 0.0f64;
                                                    *collected_temp_tensor.offset(
                                                        (CGlobals::CDDF_freq_grid_total_number
                                                            + CGlobals::k)
                                                            as isize,
                                                    ) = 0.0f64;
                                                    *collected_temp_tensor.offset(
                                                        (CGlobals::l + CGlobals::k) as isize,
                                                    ) = 0.0f64;
                                                    *collected_temp_tensor
                                                        .offset((o + CGlobals::k) as isize) =
                                                        0.0f64;
                                                    *temp_tensor.offset(CGlobals::k as isize) =
                                                        (*(*(*(*CGlobals::cd_tensor
                                                            .offset(sp as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .r;
                                                    *temp_tensor.offset(
                                                        (CGlobals::CDDF_freq_grid_total_number
                                                            + CGlobals::k)
                                                            as isize,
                                                    ) = (*(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .i;
                                                    *temp_tensor.offset(
                                                        (CGlobals::l + CGlobals::k) as isize,
                                                    ) = (*(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize))
                                                    .r;
                                                    *temp_tensor
                                                        .offset((o + CGlobals::k) as isize) =
                                                        (*(*(*(*CGlobals::df_tensor
                                                            .offset(sp as isize))
                                                        .offset(CGlobals::i as isize))
                                                        .offset(CGlobals::j as isize))
                                                        .offset(CGlobals::k as isize))
                                                        .i;
                                                }
                                                CGlobals::k += 1;
                                            }
                                        }
                                        MPI_Reduce(
                                            temp_tensor as *const ::core::ffi::c_void,
                                            collected_temp_tensor as *mut ::core::ffi::c_void,
                                            CGlobals::CDDF_freq_grid_total_number
                                                * 4 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            &raw mut CGlobals::ompi_mpi_op_sum
                                                as *mut ::core::ffi::c_void
                                                as MPI_Op,
                                            0 as ::core::ffi::c_int,
                                            CGlobals::mpi_comm_level1,
                                        );
                                        'port_c_scope_31223: {
                                            CGlobals::k = 0 as ::core::ffi::c_int;
                                            while CGlobals::k
                                                < CGlobals::CDDF_freq_grid_total_number
                                            {
                                                'port_c_scope_31448: {
                                                    *(*(*(*CGlobals::cd_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize) = Complex(
                                                        *collected_temp_tensor
                                                            .offset(CGlobals::k as isize),
                                                        *collected_temp_tensor.offset(
                                                            (CGlobals::CDDF_freq_grid_total_number
                                                                + CGlobals::k)
                                                                as isize,
                                                        ),
                                                    );
                                                    *(*(*(*CGlobals::df_tensor
                                                        .offset(sp as isize))
                                                    .offset(CGlobals::i as isize))
                                                    .offset(CGlobals::j as isize))
                                                    .offset(CGlobals::k as isize) = Complex(
                                                        *collected_temp_tensor.offset(
                                                            (CGlobals::l + CGlobals::k) as isize,
                                                        ),
                                                        *collected_temp_tensor
                                                            .offset((o + CGlobals::k) as isize),
                                                    );
                                                }
                                                CGlobals::k += 1;
                                            }
                                        }
                                        (*(*(*CGlobals::cd_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .r = 2.0f64
                                            * (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r
                                            - (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .r;
                                        (*(*(*CGlobals::cd_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .i = 2.0f64
                                            * (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .i
                                            - (*(*(*(*CGlobals::cd_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .i;
                                        (*(*(*CGlobals::df_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .r = 2.0f64
                                            * (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .r
                                            - (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .r;
                                        (*(*(*CGlobals::df_tensor_omega0.offset(sp as isize))
                                            .offset(CGlobals::i as isize))
                                        .offset(CGlobals::j as isize))
                                        .i = 2.0f64
                                            * (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .i
                                            - (*(*(*(*CGlobals::df_tensor.offset(sp as isize))
                                                .offset(CGlobals::i as isize))
                                            .offset(CGlobals::j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .i;
                                    }
                                    CGlobals::j += 1;
                                }
                            }
                        }
                        CGlobals::i += 1;
                    }
                }
            }
            sp += 1;
        }
    }
    free(collected_temp_tensor as *mut ::core::ffi::c_void);
    free(temp_tensor as *mut ::core::ffi::c_void);
    if myid == Host_ID {
        Print_optical(
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
        );
    }
    Free_optical_2(n);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_op_sum: ompi_predefined_op_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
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
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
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
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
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
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut CpyCell: ::core::ffi::c_int;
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
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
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
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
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
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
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
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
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
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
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
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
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
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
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
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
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
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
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
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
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
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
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
    pub static mut j: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut i: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut l: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut total_spins: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut d: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut k: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut CDDF_freq_grid_total_number: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut tnos: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut n0: ::core::ffi::c_uint = 0;
    #[no_mangle]
    pub static mut conductivity_unit: ::core::ffi::c_double = 4599847.9907856912f64;
    #[no_mangle]
    pub static mut dielectricless_unit: ::core::ffi::c_double = 366044.28814557f64;
    #[no_mangle]
    pub static mut eta: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut eta2: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut range_Ha: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut step: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut cd_tensor: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut df_tensor: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut cd_tensor_omega0: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut df_tensor_omega0: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    #[no_mangle]
    pub static mut myid2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut numprocs2: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
pub struct ompi_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}
