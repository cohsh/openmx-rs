// Original source: source/Eff_Hub_Pot.c.
// /**********************************************************************
//   Eff_Hub_Pot.c:
//
//      Eff_Hub_Pot.c is a subroutine to construct effective potential
//      for obtaining the effective Hubbard Hamiltonial in LDA+U calculation.
//
//   Log of Eff_Hub_Pot.c:
//
//       4/Aug/2004  Released by M.J.Han (--- MJ)
//      29/Nov/2004  Modified by T.Ozaki (AIST)
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);

    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Isend(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
    ) -> ::core::ffi::c_int;
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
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
pub type MPI_Request = *mut ompi_request_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ompi_status_public_t {
    pub MPI_SOURCE: ::core::ffi::c_int,
    pub MPI_TAG: ::core::ffi::c_int,
    pub MPI_ERROR: ::core::ffi::c_int,
    pub _cancelled: ::core::ffi::c_int,
    pub _ucount: size_t,
}
pub type MPI_Status = ompi_status_public_t;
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

#[no_mangle]
pub unsafe extern "C" fn Eff_Hub_Pot(
    mut SCF_iter: ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut waig: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut il1: ::core::ffi::c_int = 0;
    let mut il2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut Mi_AN: ::core::ffi::c_int = 0;
    let mut Mk_AN: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_9728: {
            if CGlobals::Hub_U_occupation == 0 as ::core::ffi::c_int {
                'port_c_scope_10175: {
                    H_U_onsite();
                }
            } else if CGlobals::Hub_U_occupation == 1 as ::core::ffi::c_int {
                'port_c_scope_10178: {
                    H_U_full(SCF_iter, OLP0);
                }
            } else if CGlobals::Hub_U_occupation == 2 as ::core::ffi::c_int {
                'port_c_scope_10181: {
                    H_U_dual(SCF_iter, OLP0);
                }
            }
        }
    } else {
        'port_c_scope_9729: {
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                && CGlobals::SO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_9732: {
                    'port_c_scope_9733: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_9737: {
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_9742: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= fan {
                                        'port_c_scope_9746: {
                                            jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(j as isize);
                                            Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            'port_c_scope_9751: {
                                                m = 0 as ::core::ffi::c_int;
                                                while m < tno0 {
                                                    'port_c_scope_9922: {
                                                        'port_c_scope_9923: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < tno1 {
                                                                'port_c_scope_9927: {
                                                                    *(*(*(*(*CGlobals::iHNL.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        *(*(*(*(*CGlobals::iHNL0.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize);
                                                                    *(*(*(*(*CGlobals::iHNL.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        *(*(*(*(*CGlobals::iHNL0.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize);
                                                                    *(*(*(*(*CGlobals::iHNL.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        *(*(*(*(*CGlobals::iHNL0.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize);
                                                                }
                                                                n += 1;
                                                            }
                                                        }
                                                    }
                                                    m += 1;
                                                }
                                            }
                                            if CGlobals::core_hole_state_flag
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_9754: {
                                                    'port_c_scope_9755: {
                                                        m = 0 as ::core::ffi::c_int;
                                                        while m < tno0 {
                                                            'port_c_scope_9759: {
                                                                'port_c_scope_9760: {
                                                                    n = 0 as ::core::ffi::c_int;
                                                                    while n < tno1 {
                                                                        'port_c_scope_9764: {
                                                                            *(*(*(*(*CGlobals::iHNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize)
                                                                                += *(*(*(*(*CGlobals::iHCH.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize);
                                                                            *(*(*(*(*CGlobals::iHNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize)
                                                                                += *(*(*(*(*CGlobals::iHCH.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize);
                                                                            *(*(*(*(*CGlobals::iHNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize)
                                                                                += *(*(*(*(*CGlobals::iHCH.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize);
                                                                        }
                                                                        n += 1;
                                                                    }
                                                                }
                                                            }
                                                            m += 1;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            Mc_AN += 1;
                        }
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn H_U_onsite() {
    let mut spin: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut waig: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut il1: ::core::ffi::c_int = 0;
    let mut il2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut Mi_AN: ::core::ffi::c_int = 0;
    let mut Mk_AN: ::core::ffi::c_int = 0;
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_13981: {
            'port_c_scope_14561: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_14565: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_14570: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_14574: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    if j == 0 as ::core::ffi::c_int {
                                        'port_c_scope_14581: {
                                            'port_c_scope_14647: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin <= CGlobals::SpinP_switch {
                                                    'port_c_scope_14651: {
                                                        'port_c_scope_14652: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < tno0 {
                                                                'port_c_scope_14656: {
                                                                    'port_c_scope_14657: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < tno1 {
                                                                            'port_c_scope_14661: {
                                                                                *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) = *(*(*(*CGlobals::v_eff.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize);
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                    spin += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_14582: {
                                            'port_c_scope_14583: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin <= CGlobals::SpinP_switch {
                                                    'port_c_scope_14587: {
                                                        'port_c_scope_14588: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < tno0 {
                                                                'port_c_scope_14592: {
                                                                    'port_c_scope_14593: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < tno1 {
                                                                            'port_c_scope_14597: {
                                                                                *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) = 0.0f64;
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                    spin += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    } else {
        'port_c_scope_13982: {
            'port_c_scope_13983: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_13987: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_13992: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_13996: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    if j == 0 as ::core::ffi::c_int {
                                        'port_c_scope_14003: {
                                            'port_c_scope_14106: {
                                                m = 0 as ::core::ffi::c_int;
                                                while m < tno0 {
                                                    'port_c_scope_14110: {
                                                        'port_c_scope_14111: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < tno1 {
                                                                'port_c_scope_14115: {
                                                                    *(*(*(*(*CGlobals::H_Hub.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        (*(*(*(*(*CGlobals::NC_v_eff
                                                                            .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize))
                                                                        .r;
                                                                    *(*(*(*(*CGlobals::H_Hub.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        (*(*(*(*(*CGlobals::NC_v_eff
                                                                            .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize))
                                                                        .r;
                                                                    *(*(*(*(*CGlobals::H_Hub.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) =
                                                                        (*(*(*(*(*CGlobals::NC_v_eff
                                                                            .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize))
                                                                        .r;
                                                                    *(*(*(*(*CGlobals::iHNL.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize) = *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize)
                                                                        + CGlobals::F_U_flag as ::core::ffi::c_double
                                                                            * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize))
                                                                                .i;
                                                                    *(*(*(*(*CGlobals::iHNL.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize) = *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize)
                                                                        + CGlobals::F_U_flag as ::core::ffi::c_double
                                                                            * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize))
                                                                                .i;
                                                                    *(*(*(*(*CGlobals::iHNL.offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize) = *(*(*(*(*CGlobals::iHNL0
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(j as isize))
                                                                        .offset(m as isize))
                                                                        .offset(n as isize)
                                                                        + CGlobals::F_U_flag as ::core::ffi::c_double
                                                                            * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(n as isize))
                                                                                .i;
                                                                }
                                                                n += 1;
                                                            }
                                                        }
                                                    }
                                                    m += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_14004: {
                                            'port_c_scope_14005: {
                                                m = 0 as ::core::ffi::c_int;
                                                while m < tno0 {
                                                    'port_c_scope_14009: {
                                                        'port_c_scope_14010: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < tno1 {
                                                                'port_c_scope_14014: {
                                                                    *(*(*(*(*CGlobals::H_Hub
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::H_Hub
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) = 0.0f64;
                                                                    *(*(*(*(*CGlobals::H_Hub
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(j as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) = 0.0f64;
                                                                }
                                                                n += 1;
                                                            }
                                                        }
                                                    }
                                                    m += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    };
}
unsafe extern "C" fn H_U_full(
    mut SCF_iter: ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut waig: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut il1: ::core::ffi::c_int = 0;
    let mut il2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut Mi_AN: ::core::ffi::c_int = 0;
    let mut Mk_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut Resum00: ::core::ffi::c_double = 0.;
    let mut Resum11: ::core::ffi::c_double = 0.;
    let mut Resum01: ::core::ffi::c_double = 0.;
    let mut Imsum00: ::core::ffi::c_double = 0.;
    let mut Imsum11: ::core::ffi::c_double = 0.;
    let mut Imsum01: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if SCF_iter <= 2 as ::core::ffi::c_int {
        'port_c_scope_12969: {
            'port_c_scope_12970: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_13579: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_13584: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13690: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13701: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_13737: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_13742: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_13746: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                                size1 += tno1 * tno2;
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        *Snd_S_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_13691: {
                                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13631: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_int
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_S_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_13632: {
                                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        } else {
                            'port_c_scope_13585: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_12972: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_12976: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_12981: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13291: {
                                        size1 = *Snd_S_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13295: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_13328: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_13333: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_13337: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_13341: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_13345: {
                                                                            'port_c_scope_13346: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_13350: {
                                                                                        *tmp_array.offset(num as isize) = *(*(*(*OLP0
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        num += 1;
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13025: {
                                        size2 = *Rcv_S_Size.offset(IDR as isize);
                                        tmp_array2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        MPI_Recv(
                                            tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            size2,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_13031: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_13043: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_13048: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_13052: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_13056: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_13060: {
                                                                            'port_c_scope_13061: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_13065: {
                                                                                        *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                        num += 1;
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_12986: {
                                        MPI_Wait(&raw mut request, &raw mut stat);
                                        free(tmp_array as *mut ::core::ffi::c_void);
                                    }
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_11505: {
            'port_c_scope_12540: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_12544: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_12549: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_12553: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::S_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    'port_c_scope_12558: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_12822: {
                                                'port_c_scope_12823: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < tno0 {
                                                        'port_c_scope_12827: {
                                                            'port_c_scope_12828: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < tno1 {
                                                                    'port_c_scope_12832: {
                                                                        *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(m as isize))
                                                                            .offset(n as isize) = 0.0f64;
                                                                    }
                                                                    n += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                            }
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_12559: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= fan {
                                            'port_c_scope_12563: {
                                                kg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(k as isize);
                                                Mk_AN = *CGlobals::F_G2M.offset(kg as isize);
                                                wakg = *CGlobals::WhatSpecies.offset(kg as isize);
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_NO.offset(wakg as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_12571: {
                                                        'port_c_scope_12572: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < tno0 {
                                                                'port_c_scope_12576: {
                                                                    'port_c_scope_12577: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < tno1 {
                                                                            'port_c_scope_12581: {
                                                                                'port_c_scope_12582: {
                                                                                    spin = 0 as ::core::ffi::c_int;
                                                                                    while spin <= CGlobals::SpinP_switch {
                                                                                        'port_c_scope_12586: {
                                                                                            sum = 0.0f64;
                                                                                            'port_c_scope_12588: {
                                                                                                a = 0 as ::core::ffi::c_int;
                                                                                                while a < tno2 {
                                                                                                    'port_c_scope_12648: {
                                                                                                        'port_c_scope_12649: {
                                                                                                            b = 0 as ::core::ffi::c_int;
                                                                                                            while b < tno2 {
                                                                                                                'port_c_scope_12653: {
                                                                                                                    sum
                                                                                                                        += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                            .offset(m as isize))
                                                                                                                            .offset(a as isize)
                                                                                                                            * *(*(*(*CGlobals::v_eff.offset(spin as isize))
                                                                                                                                .offset(Mk_AN as isize))
                                                                                                                                .offset(a as isize))
                                                                                                                                .offset(b as isize)
                                                                                                                            * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                                .offset(n as isize))
                                                                                                                                .offset(b as isize);
                                                                                                                }
                                                                                                                b += 1;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    a += 1;
                                                                                                }
                                                                                            }
                                                                                            if 3 as ::core::ffi::c_int <= spin {
                                                                                                *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(j as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize) = 0.0f64;
                                                                                            } else {
                                                                                                *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(j as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize) += sum;
                                                                                            }
                                                                                        }
                                                                                        spin += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    } else {
        'port_c_scope_11506: {
            'port_c_scope_11507: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_11511: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_11516: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_11520: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::S_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    'port_c_scope_11525: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < tno0 {
                                            'port_c_scope_12232: {
                                                'port_c_scope_12233: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < tno1 {
                                                        'port_c_scope_12237: {
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.0f64;
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.0f64;
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.0f64;
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize);
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize);
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize);
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                    'port_c_scope_11526: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= fan {
                                            'port_c_scope_11530: {
                                                kg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(k as isize);
                                                Mk_AN = *CGlobals::F_G2M.offset(kg as isize);
                                                wakg = *CGlobals::WhatSpecies.offset(kg as isize);
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_NO.offset(wakg as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_11538: {
                                                        'port_c_scope_11539: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < tno0 {
                                                                'port_c_scope_11543: {
                                                                    'port_c_scope_11544: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < tno1 {
                                                                            'port_c_scope_11548: {
                                                                                Resum00 = 0.0f64;
                                                                                Resum11 = 0.0f64;
                                                                                Resum01 = 0.0f64;
                                                                                Imsum00 = 0.0f64;
                                                                                Imsum11 = 0.0f64;
                                                                                Imsum01 = 0.0f64;
                                                                                'port_c_scope_11555: {
                                                                                    a = 0 as ::core::ffi::c_int;
                                                                                    while a < tno2 {
                                                                                        'port_c_scope_11725: {
                                                                                            'port_c_scope_11726: {
                                                                                                b = 0 as ::core::ffi::c_int;
                                                                                                while b < tno2 {
                                                                                                    'port_c_scope_11730: {
                                                                                                        Resum00
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .r
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                        Resum11
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .r
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                        Resum01
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .r
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                        Imsum00
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .i
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                        Imsum11
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .i
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                        Imsum01
                                                                                                            += *(*(*(*OLP0.offset(Mc_AN as isize)).offset(k as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(a as isize)
                                                                                                                * (*(*(*(*(*CGlobals::NC_v_eff
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mk_AN as isize))
                                                                                                                    .offset(a as isize))
                                                                                                                    .offset(b as isize))
                                                                                                                    .i
                                                                                                                * *(*(*(*OLP0.offset(Mj_AN as isize)).offset(kl as isize))
                                                                                                                    .offset(n as isize))
                                                                                                                    .offset(b as isize);
                                                                                                    }
                                                                                                    b += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        a += 1;
                                                                                    }
                                                                                }
                                                                                *(*(*(*(*CGlobals::H_Hub.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) += Resum00;
                                                                                *(*(*(*(*CGlobals::H_Hub.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) += Resum11;
                                                                                *(*(*(*(*CGlobals::H_Hub.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) += Resum01;
                                                                                *(*(*(*(*CGlobals::iHNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize)
                                                                                    += CGlobals::F_U_flag as ::core::ffi::c_double * Imsum00;
                                                                                *(*(*(*(*CGlobals::iHNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize)
                                                                                    += CGlobals::F_U_flag as ::core::ffi::c_double * Imsum11;
                                                                                *(*(*(*(*CGlobals::iHNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize)
                                                                                    += CGlobals::F_U_flag as ::core::ffi::c_double * Imsum01;
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn H_U_dual(
    mut SCF_iter: ::core::ffi::c_int,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut waig: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut il1: ::core::ffi::c_int = 0;
    let mut il2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut Mi_AN: ::core::ffi::c_int = 0;
    let mut Mk_AN: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut Resum00: ::core::ffi::c_double = 0.;
    let mut Resum11: ::core::ffi::c_double = 0.;
    let mut Resum01: ::core::ffi::c_double = 0.;
    let mut Imsum00: ::core::ffi::c_double = 0.;
    let mut Imsum11: ::core::ffi::c_double = 0.;
    let mut Imsum01: ::core::ffi::c_double = 0.;
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_10205: {
            'port_c_scope_11154: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_11158: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_11163: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_11167: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    'port_c_scope_11172: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_11176: {
                                                'port_c_scope_11177: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < tno0 {
                                                        'port_c_scope_11181: {
                                                            'port_c_scope_11182: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < tno1 {
                                                                    'port_c_scope_11186: {
                                                                        tmp0 = 0.0f64;
                                                                        'port_c_scope_11188: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < tno0 {
                                                                                'port_c_scope_11274: {
                                                                                    tmp0
                                                                                        += *(*(*(*CGlobals::v_eff.offset(spin as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize)
                                                                                            * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(n as isize);
                                                                                }
                                                                                k += 1;
                                                                            }
                                                                        }
                                                                        'port_c_scope_11189: {
                                                                            k = 0 as ::core::ffi::c_int;
                                                                            while k < tno1 {
                                                                                'port_c_scope_11222: {
                                                                                    tmp0
                                                                                        += *(*(*(*CGlobals::v_eff.offset(spin as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(n as isize)
                                                                                            * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(k as isize);
                                                                                }
                                                                                k += 1;
                                                                            }
                                                                        }
                                                                        *(*(*(*(*CGlobals::H_Hub.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(m as isize))
                                                                            .offset(n as isize) = 0.5f64 * tmp0;
                                                                    }
                                                                    n += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                            }
                                            spin += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    } else {
        'port_c_scope_10206: {
            'port_c_scope_10207: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_10211: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        'port_c_scope_10216: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= fan {
                                'port_c_scope_10220: {
                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(j as isize);
                                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                    'port_c_scope_10225: {
                                        m = 0 as ::core::ffi::c_int;
                                        while m < tno0 {
                                            'port_c_scope_10229: {
                                                'port_c_scope_10230: {
                                                    n = 0 as ::core::ffi::c_int;
                                                    while n < tno1 {
                                                        'port_c_scope_10234: {
                                                            Resum00 = 0.0f64;
                                                            Resum11 = 0.0f64;
                                                            Resum01 = 0.0f64;
                                                            Imsum00 = 0.0f64;
                                                            Imsum11 = 0.0f64;
                                                            Imsum01 = 0.0f64;
                                                            'port_c_scope_10241: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < tno0 {
                                                                    'port_c_scope_10763: {
                                                                        Resum00
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                        Resum11
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                        Resum01
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                        Imsum00
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                        Imsum11
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                        Imsum01
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(m as isize))
                                                                                .offset(k as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(n as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            'port_c_scope_10242: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < tno1 {
                                                                    'port_c_scope_10490: {
                                                                        Resum00
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                        Resum11
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                        Resum01
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .r
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                        Imsum00
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                        Imsum11
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                        Imsum01
                                                                            += (*(*(*(*(*CGlobals::NC_v_eff
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mj_AN as isize))
                                                                                .offset(k as isize))
                                                                                .offset(n as isize))
                                                                                .i
                                                                                * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(j as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize);
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.5f64 * Resum00;
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.5f64 * Resum11;
                                                            *(*(*(*(*CGlobals::H_Hub.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) = 0.5f64 * Resum01;
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize)
                                                                    + 0.5f64
                                                                        * CGlobals::F_U_flag
                                                                            as ::core::ffi::c_double
                                                                        * Imsum00;
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize)
                                                                    + 0.5f64
                                                                        * CGlobals::F_U_flag
                                                                            as ::core::ffi::c_double
                                                                        * Imsum11;
                                                            *(*(*(*(*CGlobals::iHNL.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(j as isize))
                                                            .offset(m as isize))
                                                            .offset(n as isize) =
                                                                *(*(*(*(*CGlobals::iHNL0
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(m as isize))
                                                                .offset(n as isize)
                                                                    + 0.5f64
                                                                        * CGlobals::F_U_flag
                                                                            as ::core::ffi::c_double
                                                                        * Imsum01;
                                                        }
                                                        n += 1;
                                                    }
                                                }
                                            }
                                            m += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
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
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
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
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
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
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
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
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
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
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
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
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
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
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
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
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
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
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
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
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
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
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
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
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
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
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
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
pub struct ompi_request_t {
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
