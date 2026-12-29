// Original source: source/Occupation_Number_LDA_U-0.c (not built by the original makefile).
// /**********************************************************************
//   Occupation_Number_LDA_U.c:
//
//     Occupation_Number_LDA_U.c is a subrutine to calculate occupation
//     number for LDA+U method.
//
//   Log of Occupation_Number_LDA_U.c:
//
//      14/April/2004   -- Released by M.J.Han (MJ)
//      29/Nov  /2004   -- Modified by T.Ozaki (AIST)
//      16/Feb  /2006   -- a constraint DFT for spin orientation
//                         was added by T.Ozaki (AIST)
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
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn EulerAngle_Spin(
        quickcalc_flag: ::core::ffi::c_int,
        Re11: ::core::ffi::c_double,
        Re22: ::core::ffi::c_double,
        Re12: ::core::ffi::c_double,
        Im12: ::core::ffi::c_double,
        Re21: ::core::ffi::c_double,
        Im21: ::core::ffi::c_double,
        Nup: *mut ::core::ffi::c_double,
        Ndown: *mut ::core::ffi::c_double,
        t: *mut ::core::ffi::c_double,
        p: *mut ::core::ffi::c_double,
    );
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    fn rnd(width: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    fn Cadd(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Csub(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cmul(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cdiv(a: dcomplex, b: dcomplex) -> dcomplex;
    fn RCmul(x: ::core::ffi::c_double, a: dcomplex) -> dcomplex;
    fn Csin(a: dcomplex) -> dcomplex;
    fn Ccos(a: dcomplex) -> dcomplex;
    fn Cexp(a: dcomplex) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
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
pub type MPI_Op = *mut ompi_op_t;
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
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const SCF_Enhance_OP: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub unsafe extern "C" fn Occupation_Number_LDA_U(
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut dUele: ::core::ffi::c_double,
    mut ECE: *mut ::core::ffi::c_double,
    mut mode: *mut ::core::ffi::c_char,
) {
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut mul3: ::core::ffi::c_int = 0;
    let mut mul4: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut to3: ::core::ffi::c_int = 0;
    let mut to4: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut Uvalue: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::Hub_U_occupation == 0 as ::core::ffi::c_int {
        'port_c_scope_32875: {
            occupation_onsite();
        }
    } else if CGlobals::Hub_U_occupation == 1 as ::core::ffi::c_int {
        'port_c_scope_32878: {
            occupation_full();
        }
    } else if CGlobals::Hub_U_occupation == 2 as ::core::ffi::c_int {
        'port_c_scope_32881: {
            occupation_dual();
        }
    }
    if SCF_iter < SCF_Enhance_OP
        && SucceedReadingDMfile == 0 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_29062: {
            'port_c_scope_29063: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_29067: {
                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                            Induce_Orbital_Polarization(Mc_AN);
                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                            Induce_Orbital_Polarization_Together(Mc_AN);
                        } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            Induce_NC_Orbital_Polarization(Mc_AN);
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        make_v_eff(SCF_iter, SucceedReadingDMfile, dUele);
    } else {
        make_NC_v_eff(SCF_iter, SucceedReadingDMfile, dUele, ECE);
    }
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10028: {
            if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                Output_Collinear_OcpN();
            } else {
                Output_NonCollinear_OcpN();
            }
        }
    }
}
unsafe extern "C" fn mixing_occupation(mut SCF_iter: ::core::ffi::c_int) {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut mixw0: ::core::ffi::c_double = 0.;
    let mut mixw1: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_47972: {
            mixw0 = 1.0f64;
            mixw1 = 0.0f64;
        }
    } else {
        'port_c_scope_47973: {
            mixw0 = 1.0f64;
            mixw1 = 1.0f64 - mixw0;
        }
    }
    'port_c_scope_47623: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_47627: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                    'port_c_scope_47632: {
                        if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_47636: {
                                'port_c_scope_47793: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_47797: {
                                            'port_c_scope_47798: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_47802: {
                                                        'port_c_scope_47803: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_47807: {
                                                                    tmp = mixw0
                                                                        * *(*(*(*(*CGlobals::DM_onsite
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                        + mixw1
                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = tmp;
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = tmp;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                        } else {
                            'port_c_scope_47637: {
                                'port_c_scope_47638: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_47642: {
                                            'port_c_scope_47643: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_CNO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_47647: {
                                                        'port_c_scope_47648: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_CNO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_47652: {
                                                                    tmp = mixw0
                                                                        * *(*(*(*(*CGlobals::DM_onsite
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize)
                                                                        + mixw1
                                                                            * *(*(*(*(*CGlobals::DM_onsite
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = tmp;
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = tmp;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_47633: {}
                }
            }
            Mc_AN += 1;
        }
    };
}
unsafe extern "C" fn occupation_onsite() {
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut mul3: ::core::ffi::c_int = 0;
    let mut mul4: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut to3: ::core::ffi::c_int = 0;
    let mut to4: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut Cnt_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    Cnt_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_44027: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_45082: {
                let fresh36 = &raw mut *Cnt_index.offset(i as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_45084: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_45088: {
                            let fresh37 =
                                &raw mut *(*Cnt_index.offset(i as isize)).offset(j as isize);
                            *fresh37 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_44028: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_44103: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                    'port_c_scope_44130: {
                        if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_44555: {
                                'port_c_scope_44951: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_44955: {
                                            'port_c_scope_44956: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_44960: {
                                                        'port_c_scope_44961: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_44965: {
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) =
                                                                        *(*(*(*(*(*CGlobals::DM.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(spin as isize))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
                                        spin += 1;
                                    }
                                }
                            }
                        } else {
                            'port_c_scope_44556: {
                                to3 = 0 as ::core::ffi::c_int;
                                'port_c_scope_44558: {
                                    l1 = 0 as ::core::ffi::c_int;
                                    while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                        'port_c_scope_44876: {
                                            'port_c_scope_44877: {
                                                mul3 = 0 as ::core::ffi::c_int;
                                                while mul3
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                                {
                                                    'port_c_scope_44881: {
                                                        'port_c_scope_44882: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1
                                                                < 2 as ::core::ffi::c_int * l1
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_44886: {
                                                                    *(*(*Cnt_index
                                                                        .offset(l1 as isize))
                                                                    .offset(mul3 as isize))
                                                                    .offset(m1 as isize) = to3;
                                                                    to3 += 1;
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                    }
                                                    mul3 += 1;
                                                }
                                            }
                                        }
                                        l1 += 1;
                                    }
                                }
                                'port_c_scope_44559: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_44563: {
                                            to1 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_44565: {
                                                l1 = 0 as ::core::ffi::c_int;
                                                while l1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_44569: {
                                                        'port_c_scope_44570: {
                                                            mul1 = 0 as ::core::ffi::c_int;
                                                            while mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(wan1 as isize))
                                                                .offset(l1 as isize)
                                                            {
                                                                'port_c_scope_44574: {
                                                                    'port_c_scope_44575: {
                                                                        m1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while m1
                                                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_44579: {
                                                                                to2 = 0 as ::core::ffi::c_int;
                                                                                'port_c_scope_44581: {
                                                                                    l2 = 0 as ::core::ffi::c_int;
                                                                                    while l2 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                                                                        'port_c_scope_44589: {
                                                                                            'port_c_scope_44590: {
                                                                                                mul2 = 0 as ::core::ffi::c_int;
                                                                                                while mul2
                                                                                                    < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                                        .offset(l2 as isize)
                                                                                                {
                                                                                                    'port_c_scope_44594: {
                                                                                                        'port_c_scope_44595: {
                                                                                                            m2 = 0 as ::core::ffi::c_int;
                                                                                                            while m2
                                                                                                                < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                            {
                                                                                                                'port_c_scope_44599: {
                                                                                                                    sum = 0.0f64;
                                                                                                                    'port_c_scope_44601: {
                                                                                                                        mul3 = 0 as ::core::ffi::c_int;
                                                                                                                        while mul3
                                                                                                                            < *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                                                                                                .offset(l1 as isize)
                                                                                                                        {
                                                                                                                            'port_c_scope_44635: {
                                                                                                                                'port_c_scope_44636: {
                                                                                                                                    mul4 = 0 as ::core::ffi::c_int;
                                                                                                                                    while mul4
                                                                                                                                        < *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                                                                                                            .offset(l2 as isize)
                                                                                                                                    {
                                                                                                                                        'port_c_scope_44640: {
                                                                                                                                            to3 = *(*(*Cnt_index.offset(l1 as isize))
                                                                                                                                                .offset(mul3 as isize))
                                                                                                                                                .offset(m1 as isize);
                                                                                                                                            to4 = *(*(*Cnt_index.offset(l2 as isize))
                                                                                                                                                .offset(mul4 as isize))
                                                                                                                                                .offset(m2 as isize);
                                                                                                                                            sum
                                                                                                                                                += *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                                                                                    .offset(to3 as isize))
                                                                                                                                                    .offset(mul1 as isize)
                                                                                                                                                    * *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(to4 as isize))
                                                                                                                                                        .offset(mul2 as isize)
                                                                                                                                                    * *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                                        .offset(spin as isize))
                                                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                                        .offset(to3 as isize))
                                                                                                                                                        .offset(to4 as isize);
                                                                                                                                        }
                                                                                                                                        mul4 += 1;
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                            mul3 += 1;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    *(*(*(*(*CGlobals::DM_onsite.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(spin as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset(to1 as isize))
                                                                                                                        .offset(to2 as isize) = sum;
                                                                                                                    to2 += 1;
                                                                                                                }
                                                                                                                m2 += 1;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    mul2 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        l2 += 1;
                                                                                    }
                                                                                }
                                                                                to1 += 1;
                                                                            }
                                                                            m1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                mul1 += 1;
                                                            }
                                                        }
                                                    }
                                                    l1 += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_44131: {
                        'port_c_scope_44132: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_44136: {
                                    'port_c_scope_44137: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_44141: {
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize))
                                                .offset(i as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = *(*(*(*(*(*CGlobals::iDM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = *(*(*(*(*(*CGlobals::iDM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = -*(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize))
                                                .offset(i as isize);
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
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_44029: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_44041: {
                'port_c_scope_44042: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_44058: {
                            free(*(*Cnt_index.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Cnt_index.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Cnt_index as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn occupation_full() {
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut mul3: ::core::ffi::c_int = 0;
    let mut mul4: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut to3: ::core::ffi::c_int = 0;
    let mut to4: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut hL_AN: ::core::ffi::c_int = 0;
    let mut hR_AN: ::core::ffi::c_int = 0;
    let mut MR_AN: ::core::ffi::c_int = 0;
    let mut ML_AN: ::core::ffi::c_int = 0;
    let mut GR_AN: ::core::ffi::c_int = 0;
    let mut GL_AN: ::core::ffi::c_int = 0;
    let mut Rwan: ::core::ffi::c_int = 0;
    let mut Lwan: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut Lsum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Rsum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ocn: ::core::ffi::c_double = 0.;
    let mut ReOcn00: ::core::ffi::c_double = 0.;
    let mut ReOcn11: ::core::ffi::c_double = 0.;
    let mut ReOcn01: ::core::ffi::c_double = 0.;
    let mut ImOcn00: ::core::ffi::c_double = 0.;
    let mut ImOcn11: ::core::ffi::c_double = 0.;
    let mut ImOcn01: ::core::ffi::c_double = 0.;
    let mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut iDM0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Cnt_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut Snd_DM0_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_DM0_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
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
    Cnt_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_38788: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_43866: {
                let fresh26 = &raw mut *Cnt_index.offset(i as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_43868: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_43872: {
                            let fresh27 =
                                &raw mut *(*Cnt_index.offset(i as isize)).offset(j as isize);
                            *fresh27 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    DM0 = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_38790: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_43601: {
                let fresh28 = &raw mut *DM0.offset(k as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::Matomnum + CGlobals::MatomnumF + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_43604: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                        'port_c_scope_43608: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_43762: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_43763: {
                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh29 =
                                &raw mut *(*DM0.offset(k as isize)).offset(Mc_AN as isize);
                            *fresh29 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_43611: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_43615: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_43683: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_43684: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh30 = &raw mut *(*(*DM0.offset(k as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh30 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_43618: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_43622: {
                                                    let fresh31 = &raw mut *(*(*(*DM0
                                                        .offset(k as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh31 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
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
    Snd_DM0_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_DM0_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Lsum = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Rsum = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_38795: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_43377: {
                'port_c_scope_43378: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_43382: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_NO.offset(wan1 as isize);
                            'port_c_scope_43386: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_43390: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                        'port_c_scope_43394: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_43398: {
                                                    'port_c_scope_43399: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_43403: {
                                                                *(*(*(*(*DM0
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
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
    'port_c_scope_38796: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_43071: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_43076: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_43152: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_43163: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_43199: {
                                            'port_c_scope_43200: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_43204: {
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
                                                        'port_c_scope_43209: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_43213: {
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
                                        }
                                        k += 1;
                                    }
                                }
                                *Snd_DM0_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_43153: {
                                *Snd_DM0_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_43098: {
                                tag = 999 as ::core::ffi::c_int;
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_DM0_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_43099: {
                                *Rcv_DM0_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_38798: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_42506: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_42511: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_42789: {
                                size1 = *Snd_DM0_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_42793: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_42824: {
                                            'port_c_scope_42825: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_42829: {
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
                                                        'port_c_scope_42834: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_42838: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_NO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_42842: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_42846: {
                                                                                'port_c_scope_42847: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_42851: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*DM0
                                                                                                .offset(k as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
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
                                        }
                                        k += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_42540: {
                                size2 = *Rcv_DM0_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_42545: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_42556: {
                                            Mc_AN = *CGlobals::F_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_42558: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_42562: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_42567: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_42571: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_NO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_42575: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_42579: {
                                                                                'port_c_scope_42580: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_42584: {
                                                                                            *(*(*(*(*DM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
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
                                        }
                                        k += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_42516: {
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
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_39372: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_41605: {
                    'port_c_scope_42145: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_42149: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_42153: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_42175: {
                                            'port_c_scope_42176: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_42180: {
                                                        'port_c_scope_42181: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_42185: {
                                                                    ocn = 0.0f64;
                                                                    'port_c_scope_42187: {
                                                                        hL_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        while hL_AN
                                                                            <= *CGlobals::FNAN
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_42215: {
                                                                                GL_AN = *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    hL_AN as isize,
                                                                                );
                                                                                ML_AN = *CGlobals::F_G2M
                                                                                    .offset(
                                                                                    GL_AN as isize,
                                                                                );
                                                                                Lwan = *CGlobals::WhatSpecies.offset(GL_AN as isize);
                                                                                'port_c_scope_42219: {
                                                                                    hR_AN = 0 as ::core::ffi::c_int;
                                                                                    while hR_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                                                        'port_c_scope_42223: {
                                                                                            GR_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                                                                .offset(hR_AN as isize);
                                                                                            MR_AN = *CGlobals::F_G2M.offset(GR_AN as isize);
                                                                                            Rwan = *CGlobals::WhatSpecies.offset(GR_AN as isize);
                                                                                            kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                                                                .offset(hL_AN as isize))
                                                                                                .offset(hR_AN as isize);
                                                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                                                'port_c_scope_42230: {
                                                                                                    'port_c_scope_42231: {
                                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                                        while m < *CGlobals::Spe_Total_CNO.offset(Lwan as isize) {
                                                                                                            'port_c_scope_42235: {
                                                                                                                'port_c_scope_42236: {
                                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                                    while n < *CGlobals::Spe_Total_CNO.offset(Rwan as isize) {
                                                                                                                        'port_c_scope_42240: {
                                                                                                                            ocn
                                                                                                                                += *(*(*(*(*DM0.offset(spin as isize))
                                                                                                                                    .offset(ML_AN as isize))
                                                                                                                                    .offset(kl as isize))
                                                                                                                                    .offset(m as isize))
                                                                                                                                    .offset(n as isize)
                                                                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                                        .offset(hL_AN as isize))
                                                                                                                                        .offset(i as isize))
                                                                                                                                        .offset(m as isize)
                                                                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                                        .offset(hR_AN as isize))
                                                                                                                                        .offset(j as isize))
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
                                                                                        hR_AN += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            hL_AN += 1;
                                                                        }
                                                                    }
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = ocn;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_41606: {
                    'port_c_scope_41607: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_41611: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_41615: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_41637: {
                                            'port_c_scope_41638: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_41642: {
                                                        'port_c_scope_41643: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_41647: {
                                                                    ocn = 0.0f64;
                                                                    'port_c_scope_41649: {
                                                                        hL_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        while hL_AN
                                                                            <= *CGlobals::FNAN
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_41679: {
                                                                                GL_AN = *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    hL_AN as isize,
                                                                                );
                                                                                ML_AN = *CGlobals::F_G2M
                                                                                    .offset(
                                                                                    GL_AN as isize,
                                                                                );
                                                                                Lwan = *CGlobals::WhatSpecies.offset(GL_AN as isize);
                                                                                'port_c_scope_41683: {
                                                                                    hR_AN = 0 as ::core::ffi::c_int;
                                                                                    while hR_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                                                        'port_c_scope_41687: {
                                                                                            GR_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                                                                .offset(hR_AN as isize);
                                                                                            MR_AN = *CGlobals::F_G2M.offset(GR_AN as isize);
                                                                                            Rwan = *CGlobals::WhatSpecies.offset(GR_AN as isize);
                                                                                            kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                                                                .offset(hL_AN as isize))
                                                                                                .offset(hR_AN as isize);
                                                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                                                'port_c_scope_41694: {
                                                                                                    'port_c_scope_41695: {
                                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                                        while m < *CGlobals::Spe_Total_CNO.offset(Lwan as isize) {
                                                                                                            'port_c_scope_41880: {
                                                                                                                *Lsum.offset(m as isize) = 0.0f64;
                                                                                                                'port_c_scope_41882: {
                                                                                                                    p = 0 as ::core::ffi::c_int;
                                                                                                                    while p
                                                                                                                        < *(*CGlobals::Spe_Specified_Num.offset(Lwan as isize))
                                                                                                                            .offset(m as isize)
                                                                                                                    {
                                                                                                                        'port_c_scope_41886: {
                                                                                                                            p0 = *(*(*CGlobals::Spe_Trans_Orbital.offset(Lwan as isize))
                                                                                                                                .offset(m as isize))
                                                                                                                                .offset(p as isize);
                                                                                                                            *Lsum.offset(m as isize)
                                                                                                                                += *(*(*CGlobals::CntCoes.offset(ML_AN as isize)).offset(m as isize))
                                                                                                                                    .offset(p as isize)
                                                                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                                        .offset(hL_AN as isize))
                                                                                                                                        .offset(i as isize))
                                                                                                                                        .offset(p0 as isize);
                                                                                                                        }
                                                                                                                        p += 1;
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            m += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    'port_c_scope_41696: {
                                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                                        while n < *CGlobals::Spe_Total_CNO.offset(Rwan as isize) {
                                                                                                            'port_c_scope_41773: {
                                                                                                                *Rsum.offset(n as isize) = 0.0f64;
                                                                                                                'port_c_scope_41775: {
                                                                                                                    p = 0 as ::core::ffi::c_int;
                                                                                                                    while p
                                                                                                                        < *(*CGlobals::Spe_Specified_Num.offset(Rwan as isize))
                                                                                                                            .offset(n as isize)
                                                                                                                    {
                                                                                                                        'port_c_scope_41779: {
                                                                                                                            p0 = *(*(*CGlobals::Spe_Trans_Orbital.offset(Rwan as isize))
                                                                                                                                .offset(n as isize))
                                                                                                                                .offset(p as isize);
                                                                                                                            *Rsum.offset(n as isize)
                                                                                                                                += *(*(*CGlobals::CntCoes.offset(MR_AN as isize)).offset(n as isize))
                                                                                                                                    .offset(p as isize)
                                                                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                                        .offset(hR_AN as isize))
                                                                                                                                        .offset(j as isize))
                                                                                                                                        .offset(p0 as isize);
                                                                                                                        }
                                                                                                                        p += 1;
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            n += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    'port_c_scope_41697: {
                                                                                                        m = 0 as ::core::ffi::c_int;
                                                                                                        while m < *CGlobals::Spe_Total_CNO.offset(Lwan as isize) {
                                                                                                            'port_c_scope_41701: {
                                                                                                                'port_c_scope_41702: {
                                                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                                                    while n < *CGlobals::Spe_Total_CNO.offset(Rwan as isize) {
                                                                                                                        'port_c_scope_41706: {
                                                                                                                            ocn
                                                                                                                                += *(*(*(*(*DM0.offset(spin as isize))
                                                                                                                                    .offset(ML_AN as isize))
                                                                                                                                    .offset(kl as isize))
                                                                                                                                    .offset(m as isize))
                                                                                                                                    .offset(n as isize) * *Lsum.offset(m as isize)
                                                                                                                                    * *Rsum.offset(n as isize);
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
                                                                                        hR_AN += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            hL_AN += 1;
                                                                        }
                                                                    }
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = ocn;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += 1;
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_39373: {
            iDM0 = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_39375: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_41346: {
                        let fresh32 = &raw mut *iDM0.offset(k as isize);
                        *fresh32 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::Matomnum
                                        + CGlobals::MatomnumF
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_41349: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_41353: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_41507: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_41508: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    let fresh33 =
                                        &raw mut *(*iDM0.offset(k as isize)).offset(Mc_AN as isize);
                                    *fresh33 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_41356: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_41360: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_41428: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_41429: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                let fresh34 = &raw mut *(*(*iDM0
                                                    .offset(k as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh34 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno0 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_41363: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_41367: {
                                                            let fresh35 = &raw mut *(*(*(*iDM0
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize);
                                                            *fresh35 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno1 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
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
            'port_c_scope_39376: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_41173: {
                        'port_c_scope_41174: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_41178: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(wan1 as isize);
                                    'port_c_scope_41182: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_41186: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                'port_c_scope_41190: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_41194: {
                                                            'port_c_scope_41195: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_41199: {
                                                                        *(*(*(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*(*CGlobals::iDM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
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
            'port_c_scope_39377: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_40872: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_40877: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_40949: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_40960: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_40996: {
                                                    'port_c_scope_40997: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_41001: {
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
                                                                'port_c_scope_41006: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_41010: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            size1 += tno1 * tno2;
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                        *Snd_DM0_Size.offset(IDS as isize) = size1;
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
                                    'port_c_scope_40950: {
                                        *Snd_DM0_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_40899: {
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
                                        *Rcv_DM0_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_40900: {
                                        *Rcv_DM0_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_39379: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_40294: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_40299: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_40587: {
                                        size1 = *Snd_DM0_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_40591: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_40623: {
                                                    'port_c_scope_40624: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_40628: {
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
                                                                'port_c_scope_40633: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_40637: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_40641: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_40645: {
                                                                                        'port_c_scope_40646: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_40650: {
                                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*iDM0
                                                                                                        .offset(k as isize))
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
                                                }
                                                k += 1;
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
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_40332: {
                                        size2 = *Rcv_DM0_Size.offset(IDR as isize);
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
                                        'port_c_scope_40337: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_40349: {
                                                    Mc_AN = *CGlobals::F_TopMAN
                                                        .offset(IDR as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_40351: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Rcv_Num
                                                            .offset(IDR as isize)
                                                        {
                                                            'port_c_scope_40355: {
                                                                Mc_AN += 1;
                                                                Gc_AN = *(*CGlobals::Rcv_GAN
                                                                    .offset(IDR as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_40360: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_40364: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_40368: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_40372: {
                                                                                        'port_c_scope_40373: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_40377: {
                                                                                                    *(*(*(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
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
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_40304: {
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
            'port_c_scope_39380: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_39384: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        'port_c_scope_39388: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_39412: {
                                    'port_c_scope_39413: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_39417: {
                                                ReOcn00 = 0.0f64;
                                                ReOcn11 = 0.0f64;
                                                ReOcn01 = 0.0f64;
                                                ImOcn00 = 0.0f64;
                                                ImOcn11 = 0.0f64;
                                                ImOcn01 = 0.0f64;
                                                'port_c_scope_39424: {
                                                    hL_AN = 0 as ::core::ffi::c_int;
                                                    while hL_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_39651: {
                                                            GL_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(hL_AN as isize);
                                                            ML_AN = *CGlobals::F_G2M
                                                                .offset(GL_AN as isize);
                                                            Lwan = *CGlobals::WhatSpecies
                                                                .offset(GL_AN as isize);
                                                            'port_c_scope_39655: {
                                                                hR_AN = 0 as ::core::ffi::c_int;
                                                                while hR_AN
                                                                    <= *CGlobals::FNAN
                                                                        .offset(Gc_AN as isize)
                                                                {
                                                                    'port_c_scope_39659: {
                                                                        GR_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(hR_AN as isize);
                                                                        MR_AN = *CGlobals::F_G2M
                                                                            .offset(GR_AN as isize);
                                                                        Rwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    GR_AN as isize,
                                                                                );
                                                                        kl = *(*(*CGlobals::RMI1
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(hL_AN as isize))
                                                                        .offset(hR_AN as isize);
                                                                        if 0 as ::core::ffi::c_int
                                                                            <= kl
                                                                        {
                                                                            'port_c_scope_39666: {
                                                                                'port_c_scope_39667: {
                                                                                    m = 0 as ::core::ffi::c_int;
                                                                                    while m < *CGlobals::Spe_Total_CNO.offset(Lwan as isize) {
                                                                                        'port_c_scope_39671: {
                                                                                            'port_c_scope_39672: {
                                                                                                n = 0 as ::core::ffi::c_int;
                                                                                                while n < *CGlobals::Spe_Total_CNO.offset(Rwan as isize) {
                                                                                                    'port_c_scope_39676: {
                                                                                                        ReOcn00
                                                                                                            += *(*(*(*(*DM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(n as isize);
                                                                                                        ReOcn11
                                                                                                            += *(*(*(*(*DM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(n as isize);
                                                                                                        ReOcn01
                                                                                                            += *(*(*(*(*DM0.offset(2 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(n as isize);
                                                                                                        ImOcn00
                                                                                                            += *(*(*(*(*iDM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(n as isize);
                                                                                                        ImOcn11
                                                                                                            += *(*(*(*(*iDM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
                                                                                                                    .offset(n as isize);
                                                                                                        ImOcn01
                                                                                                            += *(*(*(*(*DM0.offset(3 as ::core::ffi::c_int as isize))
                                                                                                                .offset(ML_AN as isize))
                                                                                                                .offset(kl as isize))
                                                                                                                .offset(m as isize))
                                                                                                                .offset(n as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hL_AN as isize))
                                                                                                                    .offset(i as isize))
                                                                                                                    .offset(m as isize)
                                                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(hR_AN as isize))
                                                                                                                    .offset(j as isize))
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
                                                                    hR_AN += 1;
                                                                }
                                                            }
                                                        }
                                                        hL_AN += 1;
                                                    }
                                                }
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = ReOcn00;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = ReOcn11;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .r = ReOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(j as isize))
                                                .offset(i as isize))
                                                .r = ReOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = ImOcn00;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = ImOcn11;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i = ImOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(j as isize))
                                                .offset(i as isize))
                                                .i = -ImOcn01;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    'port_c_scope_38800: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_39313: {
                'port_c_scope_39314: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_39329: {
                            free(*(*Cnt_index.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Cnt_index.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Cnt_index as *mut ::core::ffi::c_void);
    'port_c_scope_38802: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_39088: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_39090: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                        'port_c_scope_39105: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_39237: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_39238: {
                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_39107: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_39126: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_39184: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_39185: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_39128: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_39151: {
                                                    free(
                                                        *(*(*(*DM0.offset(k as isize))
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
                                            *(*(*DM0.offset(k as isize)).offset(Mc_AN as isize))
                                                .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*DM0.offset(k as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*DM0.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(DM0 as *mut ::core::ffi::c_void);
    free(Snd_DM0_Size as *mut ::core::ffi::c_void);
    free(Rcv_DM0_Size as *mut ::core::ffi::c_void);
    free(Lsum as *mut ::core::ffi::c_void);
    free(Rsum as *mut ::core::ffi::c_void);
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_38810: {
            'port_c_scope_38811: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_38823: {
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_38825: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_38841: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_38981: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_38982: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_38843: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_38863: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_38924: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_38925: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_38865: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_38889: {
                                                            free(
                                                                *(*(*(*iDM0.offset(k as isize))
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
                                                    *(*(*iDM0.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*iDM0.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(iDM0 as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn occupation_dual() {
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut mul3: ::core::ffi::c_int = 0;
    let mut mul4: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut to3: ::core::ffi::c_int = 0;
    let mut to4: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut hL_AN: ::core::ffi::c_int = 0;
    let mut hR_AN: ::core::ffi::c_int = 0;
    let mut MR_AN: ::core::ffi::c_int = 0;
    let mut ML_AN: ::core::ffi::c_int = 0;
    let mut GR_AN: ::core::ffi::c_int = 0;
    let mut GL_AN: ::core::ffi::c_int = 0;
    let mut Rwan: ::core::ffi::c_int = 0;
    let mut Lwan: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut ReOcn00: ::core::ffi::c_double = 0.;
    let mut ReOcn11: ::core::ffi::c_double = 0.;
    let mut ReOcn01: ::core::ffi::c_double = 0.;
    let mut ImOcn00: ::core::ffi::c_double = 0.;
    let mut ImOcn11: ::core::ffi::c_double = 0.;
    let mut ImOcn01: ::core::ffi::c_double = 0.;
    let mut DecMulP: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Primitive_DM: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut iDM0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut Snd_DM0_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_DM0_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ocn: ::core::ffi::c_double = 0.;
    let mut Cnt_index1: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut Cnt_index2: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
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
    Cnt_index1 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_32912: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_38617: {
                let fresh11 = &raw mut *Cnt_index1.offset(i as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_38619: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_38623: {
                            let fresh12 =
                                &raw mut *(*Cnt_index1.offset(i as isize)).offset(j as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Cnt_index2 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_32914: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_38516: {
                let fresh13 = &raw mut *Cnt_index2.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_38518: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_38522: {
                            let fresh14 =
                                &raw mut *(*Cnt_index2.offset(i as isize)).offset(j as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    DecMulP = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_32916: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_38471: {
                let fresh15 = &raw mut *DecMulP.offset(spin as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    Primitive_DM = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_32918: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_38387: {
                let fresh16 = &raw mut *Primitive_DM.offset(spin as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_38389: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_38393: {
                            let fresh17 =
                                &raw mut *(*Primitive_DM.offset(spin as isize)).offset(i as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
        'port_c_scope_33157: {
            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_37277: {
                    'port_c_scope_38091: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_38095: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_38099: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_38121: {
                                            'port_c_scope_38122: {
                                                m = 0 as ::core::ffi::c_int;
                                                while m < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_38126: {
                                                        'port_c_scope_38127: {
                                                            n = 0 as ::core::ffi::c_int;
                                                            while n < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_38131: {
                                                                    tmp0 = 0.0f64;
                                                                    'port_c_scope_38133: {
                                                                        h_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        while h_AN
                                                                            <= *CGlobals::FNAN
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                )
                                                                        {
                                                                            'port_c_scope_38161: {
                                                                                Gh_AN = *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                                wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                                                'port_c_scope_38164: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < *CGlobals::Spe_Total_NO.offset(wan2 as isize) {
                                                                                        'port_c_scope_38168: {
                                                                                            tmp0
                                                                                                += 0.5f64
                                                                                                    * (*(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset(k as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(h_AN as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset(k as isize)
                                                                                                        + *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(spin as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(h_AN as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset(k as isize)
                                                                                                            * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset(n as isize))
                                                                                                                .offset(k as isize));
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            h_AN += 1;
                                                                        }
                                                                    }
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(m as isize))
                                                                    .offset(n as isize) = tmp0;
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
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_37278: {
                    'port_c_scope_37279: {
                        Mc_AN = 1 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_37283: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                to3 = 0 as ::core::ffi::c_int;
                                'port_c_scope_37288: {
                                    l1 = 0 as ::core::ffi::c_int;
                                    while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                        'port_c_scope_37987: {
                                            'port_c_scope_37988: {
                                                mul3 = 0 as ::core::ffi::c_int;
                                                while mul3
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                                {
                                                    'port_c_scope_37992: {
                                                        'port_c_scope_37993: {
                                                            m1 = 0 as ::core::ffi::c_int;
                                                            while m1
                                                                < 2 as ::core::ffi::c_int * l1
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_37997: {
                                                                    *(*(*Cnt_index1
                                                                        .offset(l1 as isize))
                                                                    .offset(mul3 as isize))
                                                                    .offset(m1 as isize) = to3;
                                                                    to3 += 1;
                                                                }
                                                                m1 += 1;
                                                            }
                                                        }
                                                    }
                                                    mul3 += 1;
                                                }
                                            }
                                        }
                                        l1 += 1;
                                    }
                                }
                                'port_c_scope_37289: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_37918: {
                                            'port_c_scope_37919: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_37923: {
                                                        'port_c_scope_37924: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_37928: {
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                'port_c_scope_37290: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_37312: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                            wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            to3 = 0 as ::core::ffi::c_int;
                                            'port_c_scope_37317: {
                                                l1 = 0 as ::core::ffi::c_int;
                                                while l1
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(wan2 as isize)
                                                {
                                                    'port_c_scope_37800: {
                                                        'port_c_scope_37801: {
                                                            mul3 = 0 as ::core::ffi::c_int;
                                                            while mul3
                                                                < *(*CGlobals::Spe_Num_CBasis
                                                                    .offset(wan2 as isize))
                                                                .offset(l1 as isize)
                                                            {
                                                                'port_c_scope_37805: {
                                                                    'port_c_scope_37806: {
                                                                        m1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while m1
                                                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_37810: {
                                                                                *(*(*Cnt_index2.offset(l1 as isize)).offset(mul3 as isize))
                                                                                    .offset(m1 as isize) = to3;
                                                                                to3 += 1;
                                                                            }
                                                                            m1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                mul3 += 1;
                                                            }
                                                        }
                                                    }
                                                    l1 += 1;
                                                }
                                            }
                                            'port_c_scope_37318: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin <= CGlobals::SpinP_switch {
                                                    'port_c_scope_37494: {
                                                        to1 = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_37496: {
                                                            l1 = 0 as ::core::ffi::c_int;
                                                            while l1
                                                                <= *CGlobals::Spe_MaxL_Basis
                                                                    .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_37500: {
                                                                    'port_c_scope_37501: {
                                                                        mul1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while mul1
                                                                            < *(*CGlobals::Spe_Num_Basis
                                                                                .offset(
                                                                                    wan1 as isize,
                                                                                ))
                                                                            .offset(l1 as isize)
                                                                        {
                                                                            'port_c_scope_37505: {
                                                                                'port_c_scope_37506: {
                                                                                    m1 = 0 as ::core::ffi::c_int;
                                                                                    while m1
                                                                                        < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_37510: {
                                                                                            to2 = 0 as ::core::ffi::c_int;
                                                                                            'port_c_scope_37512: {
                                                                                                l2 = 0 as ::core::ffi::c_int;
                                                                                                while l2 <= *CGlobals::Spe_MaxL_Basis.offset(wan2 as isize) {
                                                                                                    'port_c_scope_37520: {
                                                                                                        'port_c_scope_37521: {
                                                                                                            mul2 = 0 as ::core::ffi::c_int;
                                                                                                            while mul2
                                                                                                                < *(*CGlobals::Spe_Num_Basis.offset(wan2 as isize))
                                                                                                                    .offset(l2 as isize)
                                                                                                            {
                                                                                                                'port_c_scope_37525: {
                                                                                                                    'port_c_scope_37526: {
                                                                                                                        m2 = 0 as ::core::ffi::c_int;
                                                                                                                        while m2
                                                                                                                            < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                                                        {
                                                                                                                            'port_c_scope_37530: {
                                                                                                                                sum = 0.0f64;
                                                                                                                                'port_c_scope_37532: {
                                                                                                                                    mul3 = 0 as ::core::ffi::c_int;
                                                                                                                                    while mul3
                                                                                                                                        < *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                                                                                                            .offset(l1 as isize)
                                                                                                                                    {
                                                                                                                                        'port_c_scope_37558: {
                                                                                                                                            'port_c_scope_37559: {
                                                                                                                                                mul4 = 0 as ::core::ffi::c_int;
                                                                                                                                                while mul4
                                                                                                                                                    < *(*CGlobals::Spe_Num_CBasis.offset(wan2 as isize))
                                                                                                                                                        .offset(l2 as isize)
                                                                                                                                                {
                                                                                                                                                    'port_c_scope_37563: {
                                                                                                                                                        to3 = *(*(*Cnt_index1.offset(l1 as isize))
                                                                                                                                                            .offset(mul3 as isize))
                                                                                                                                                            .offset(m1 as isize);
                                                                                                                                                        to4 = *(*(*Cnt_index2.offset(l2 as isize))
                                                                                                                                                            .offset(mul4 as isize))
                                                                                                                                                            .offset(m2 as isize);
                                                                                                                                                        sum
                                                                                                                                                            += *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                                                                                                .offset(to3 as isize))
                                                                                                                                                                .offset(mul1 as isize)
                                                                                                                                                                * *(*(*CGlobals::CntCoes.offset(Mh_AN as isize)).offset(to4 as isize))
                                                                                                                                                                    .offset(mul2 as isize)
                                                                                                                                                                * *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                                                    .offset(spin as isize))
                                                                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                                                                    .offset(h_AN as isize))
                                                                                                                                                                    .offset(to3 as isize))
                                                                                                                                                                    .offset(to4 as isize);
                                                                                                                                                    }
                                                                                                                                                    mul4 += 1;
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                        mul3 += 1;
                                                                                                                                    }
                                                                                                                                }
                                                                                                                                *(*(*Primitive_DM.offset(spin as isize))
                                                                                                                                    .offset(to1 as isize))
                                                                                                                                    .offset(to2 as isize) = sum;
                                                                                                                                to2 += 1;
                                                                                                                            }
                                                                                                                            m2 += 1;
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                                mul2 += 1;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    l2 += 1;
                                                                                                }
                                                                                            }
                                                                                            to1 += 1;
                                                                                        }
                                                                                        m1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            mul1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                l1 += 1;
                                                            }
                                                        }
                                                    }
                                                    spin += 1;
                                                }
                                            }
                                            'port_c_scope_37319: {
                                                spin = 0 as ::core::ffi::c_int;
                                                while spin <= CGlobals::SpinP_switch {
                                                    'port_c_scope_37323: {
                                                        'port_c_scope_37324: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_37328: {
                                                                    'port_c_scope_37329: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < *CGlobals::Spe_Total_NO
                                                                            .offset(wan1 as isize)
                                                                        {
                                                                            'port_c_scope_37333: {
                                                                                tmp0 = 0.0f64;
                                                                                'port_c_scope_37335: {
                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                    while k < *CGlobals::Spe_Total_NO.offset(wan2 as isize) {
                                                                                        'port_c_scope_37364: {
                                                                                            tmp0
                                                                                                += 0.5f64
                                                                                                    * (*(*(*Primitive_DM.offset(spin as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset(k as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(h_AN as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset(k as isize)
                                                                                                        + *(*(*Primitive_DM.offset(spin as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset(k as isize)
                                                                                                            * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                .offset(Mc_AN as isize))
                                                                                                                .offset(h_AN as isize))
                                                                                                                .offset(n as isize))
                                                                                                                .offset(k as isize));
                                                                                        }
                                                                                        k += 1;
                                                                                    }
                                                                                }
                                                                                *(*(*(*(*CGlobals::DM_onsite.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize) += tmp0;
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
                                        h_AN += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += 1;
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_33158: {
            DM0 = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_33160: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_37013: {
                        let fresh18 = &raw mut *DM0.offset(k as isize);
                        *fresh18 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::Matomnum
                                        + CGlobals::MatomnumF
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_37016: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_37020: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_37174: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_37175: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    let fresh19 =
                                        &raw mut *(*DM0.offset(k as isize)).offset(Mc_AN as isize);
                                    *fresh19 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_37023: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_37027: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_37095: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_37096: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                let fresh20 = &raw mut *(*(*DM0
                                                    .offset(k as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh20 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno0 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_37030: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_37034: {
                                                            let fresh21 = &raw mut *(*(*(*DM0
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize);
                                                            *fresh21 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno1 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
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
            Snd_DM0_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            Rcv_DM0_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(numprocs as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_33163: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_36817: {
                        'port_c_scope_36818: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_36822: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(wan1 as isize);
                                    'port_c_scope_36826: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_36830: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                'port_c_scope_36834: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_36838: {
                                                            'port_c_scope_36839: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_36843: {
                                                                        *(*(*(*(*DM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*(*CGlobals::DM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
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
            'port_c_scope_33164: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_36515: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_36520: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_36592: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_36603: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= CGlobals::SpinP_switch {
                                                'port_c_scope_36639: {
                                                    'port_c_scope_36640: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_36644: {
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
                                                                'port_c_scope_36649: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_36653: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            size1 += tno1 * tno2;
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                        *Snd_DM0_Size.offset(IDS as isize) = size1;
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
                                    'port_c_scope_36593: {
                                        *Snd_DM0_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_36542: {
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
                                        *Rcv_DM0_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_36543: {
                                        *Rcv_DM0_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_33166: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_35950: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_35955: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_36233: {
                                        size1 = *Snd_DM0_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_36237: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= CGlobals::SpinP_switch {
                                                'port_c_scope_36268: {
                                                    'port_c_scope_36269: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_36273: {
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
                                                                'port_c_scope_36278: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_36282: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_36286: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_36290: {
                                                                                        'port_c_scope_36291: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_36295: {
                                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*DM0
                                                                                                        .offset(k as isize))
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
                                                }
                                                k += 1;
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
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_35984: {
                                        size2 = *Rcv_DM0_Size.offset(IDR as isize);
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
                                        'port_c_scope_35989: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= CGlobals::SpinP_switch {
                                                'port_c_scope_36000: {
                                                    Mc_AN = *CGlobals::F_TopMAN
                                                        .offset(IDR as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_36002: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Rcv_Num
                                                            .offset(IDR as isize)
                                                        {
                                                            'port_c_scope_36006: {
                                                                Mc_AN += 1;
                                                                Gc_AN = *(*CGlobals::Rcv_GAN
                                                                    .offset(IDR as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_36011: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_36015: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_36019: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_36023: {
                                                                                        'port_c_scope_36024: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_36028: {
                                                                                                    *(*(*(*(*DM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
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
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_35960: {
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
            iDM0 = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_33168: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_35690: {
                        let fresh22 = &raw mut *iDM0.offset(k as isize);
                        *fresh22 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::Matomnum
                                        + CGlobals::MatomnumF
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_35693: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_35697: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_35851: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_35852: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    let fresh23 =
                                        &raw mut *(*iDM0.offset(k as isize)).offset(Mc_AN as isize);
                                    *fresh23 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_35700: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_35704: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_35772: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_35773: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                let fresh24 = &raw mut *(*(*iDM0
                                                    .offset(k as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh24 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(tno0 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_35707: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_35711: {
                                                            let fresh25 = &raw mut *(*(*(*iDM0
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize);
                                                            *fresh25 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(tno1 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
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
            'port_c_scope_33169: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_35517: {
                        'port_c_scope_35518: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_35522: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(wan1 as isize);
                                    'port_c_scope_35526: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_35530: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                'port_c_scope_35534: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_35538: {
                                                            'port_c_scope_35539: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_35543: {
                                                                        *(*(*(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = *(*(*(*(*(*CGlobals::iDM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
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
            'port_c_scope_33170: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_35216: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_35221: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_35293: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_35304: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_35340: {
                                                    'port_c_scope_35341: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_35345: {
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
                                                                'port_c_scope_35350: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_35354: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            size1 += tno1 * tno2;
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                        *Snd_DM0_Size.offset(IDS as isize) = size1;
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
                                    'port_c_scope_35294: {
                                        *Snd_DM0_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_35243: {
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
                                        *Rcv_DM0_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_35244: {
                                        *Rcv_DM0_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    MPI_Wait(&raw mut request, &raw mut stat);
                                }
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_33172: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_34638: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_34643: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_34931: {
                                        size1 = *Snd_DM0_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_34935: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_34967: {
                                                    'port_c_scope_34968: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_34972: {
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
                                                                'port_c_scope_34977: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_34981: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_34985: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_34989: {
                                                                                        'port_c_scope_34990: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_34994: {
                                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*iDM0
                                                                                                        .offset(k as isize))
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
                                                }
                                                k += 1;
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
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_34676: {
                                        size2 = *Rcv_DM0_Size.offset(IDR as isize);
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
                                        'port_c_scope_34681: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 2 as ::core::ffi::c_int {
                                                'port_c_scope_34693: {
                                                    Mc_AN = *CGlobals::F_TopMAN
                                                        .offset(IDR as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_34695: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Rcv_Num
                                                            .offset(IDR as isize)
                                                        {
                                                            'port_c_scope_34699: {
                                                                Mc_AN += 1;
                                                                Gc_AN = *(*CGlobals::Rcv_GAN
                                                                    .offset(IDR as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_34704: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_34708: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno2 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_34712: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_34716: {
                                                                                        'port_c_scope_34717: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_34721: {
                                                                                                    *(*(*(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(h_AN as isize))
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
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_34648: {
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
            'port_c_scope_33173: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_33656: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        'port_c_scope_33660: {
                            m = 0 as ::core::ffi::c_int;
                            while m < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_33684: {
                                    'port_c_scope_33685: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_33689: {
                                                ReOcn00 = 0.0f64;
                                                ReOcn11 = 0.0f64;
                                                ReOcn01 = 0.0f64;
                                                ImOcn00 = 0.0f64;
                                                ImOcn11 = 0.0f64;
                                                ImOcn01 = 0.0f64;
                                                'port_c_scope_33696: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_33925: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Mh_AN = *CGlobals::F_G2M
                                                                .offset(Gh_AN as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            kl = *(*(*CGlobals::RMI1
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            );
                                                            'port_c_scope_33930: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k < *CGlobals::Spe_Total_NO
                                                                    .offset(wan2 as isize)
                                                                {
                                                                    'port_c_scope_33934: {
                                                                        ReOcn00
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*DM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*DM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                        ReOcn11
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*DM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*DM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                        ReOcn01
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*DM0.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*DM0.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                        ImOcn00
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*iDM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*iDM0.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                        ImOcn11
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*iDM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*iDM0.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                        ImOcn01
                                                                            += 0.5f64
                                                                                * (*(*(*(*(*DM0.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(n as isize))
                                                                                        .offset(k as isize)
                                                                                    + *(*(*(*(*DM0.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mh_AN as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(n as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(k as isize));
                                                                    }
                                                                    k += 1;
                                                                }
                                                            }
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .r = ReOcn00;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .r = ReOcn11;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .r = ReOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(n as isize))
                                                .offset(m as isize))
                                                .r = ReOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .i = ImOcn00;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .i = ImOcn11;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(m as isize))
                                                .offset(n as isize))
                                                .i = ImOcn01;
                                                (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(n as isize))
                                                .offset(m as isize))
                                                .i = -ImOcn01;
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += 1;
                }
            }
            'port_c_scope_33174: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_33438: {
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_33440: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_33455: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_33587: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_33588: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_33457: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_33476: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_33534: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_33535: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_33478: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_33501: {
                                                            free(
                                                                *(*(*(*DM0.offset(k as isize))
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
                                                    *(*(*DM0.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*DM0.offset(k as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*DM0.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(DM0 as *mut ::core::ffi::c_void);
            free(Snd_DM0_Size as *mut ::core::ffi::c_void);
            free(Rcv_DM0_Size as *mut ::core::ffi::c_void);
            'port_c_scope_33178: {
                k = 0 as ::core::ffi::c_int;
                while k < 2 as ::core::ffi::c_int {
                    'port_c_scope_33190: {
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_33192: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                'port_c_scope_33208: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_33347: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_33348: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_33210: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_33230: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_33290: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_33291: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_33232: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_33256: {
                                                            free(
                                                                *(*(*(*iDM0.offset(k as isize))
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
                                                    *(*(*iDM0.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*iDM0.offset(k as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*iDM0.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(iDM0 as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_32920: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_33099: {
                'port_c_scope_33100: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_33115: {
                            free(*(*Cnt_index1.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Cnt_index1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Cnt_index1 as *mut ::core::ffi::c_void);
    'port_c_scope_32922: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_33031: {
                'port_c_scope_33032: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_33047: {
                            free(*(*Cnt_index2.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Cnt_index2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Cnt_index2 as *mut ::core::ffi::c_void);
    'port_c_scope_32924: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33001: {
                free(*DecMulP.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(DecMulP as *mut ::core::ffi::c_void);
    'port_c_scope_32926: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_32938: {
                'port_c_scope_32939: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_32955: {
                            free(*(*Primitive_DM.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*Primitive_DM.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Primitive_DM as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Induce_Orbital_Polarization(mut Mc_AN: ::core::ffi::c_int) {
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m0: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut m3: ::core::ffi::c_int = 0;
    let mut trans_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut toccpn: [::core::ffi::c_double; 5] = [0.; 5];
    let mut Ncut: ::core::ffi::c_double = 0.3f64;
    let mut Ns: ::core::ffi::c_int = 0;
    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 0 as ::core::ffi::c_int;
    } else {
        spinmax = 1 as ::core::ffi::c_int;
    }
    trans_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_31674: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_32722: {
                let fresh8 = &raw mut *trans_index.offset(l1 as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_32724: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_32728: {
                            let fresh9 =
                                &raw mut *(*trans_index.offset(l1 as isize)).offset(mul1 as isize);
                            *fresh9 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Ns = 20 as ::core::ffi::c_int;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_31677: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_32680: {
                let fresh10 = &raw mut *a.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ns as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut ::core::ffi::c_double;
    to1 = 0 as ::core::ffi::c_int;
    'port_c_scope_31680: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
            'port_c_scope_32591: {
                'port_c_scope_32592: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1
                        < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize)).offset(l1 as isize)
                    {
                        'port_c_scope_32596: {
                            'port_c_scope_32597: {
                                m1 = 0 as ::core::ffi::c_int;
                                while m1 < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int {
                                    'port_c_scope_32601: {
                                        *(*(*trans_index.offset(l1 as isize))
                                            .offset(mul1 as isize))
                                        .offset(m1 as isize) = to1;
                                        to1 += 1;
                                    }
                                    m1 += 1;
                                }
                            }
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    if *CGlobals::OrbPol_flag.offset(Gc_AN as isize) != 0 as ::core::ffi::c_int {
        'port_c_scope_31796: {
            mul1 = 0 as ::core::ffi::c_int;
            'port_c_scope_31798: {
                l1 = 2 as ::core::ffi::c_int;
                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                    'port_c_scope_31802: {
                        'port_c_scope_31803: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= spinmax {
                                'port_c_scope_31807: {
                                    'port_c_scope_31808: {
                                        m1 = 0 as ::core::ffi::c_int;
                                        while m1
                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_32451: {
                                                'port_c_scope_32452: {
                                                    m2 = 0 as ::core::ffi::c_int;
                                                    while m2
                                                        < 2 as ::core::ffi::c_int * l1
                                                            + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_32456: {
                                                            to1 = *(*(*trans_index
                                                                .offset(l1 as isize))
                                                            .offset(mul1 as isize))
                                                            .offset(m1 as isize);
                                                            to2 = *(*(*trans_index
                                                                .offset(l1 as isize))
                                                            .offset(mul1 as isize))
                                                            .offset(m2 as isize);
                                                            *(*a.offset(
                                                                (m1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                (m2 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = *(*(*(*(*(*CGlobals::DM
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(to1 as isize))
                                                            .offset(to2 as isize);
                                                        }
                                                        m2 += 1;
                                                    }
                                                }
                                            }
                                            m1 += 1;
                                        }
                                    }
                                    sum1 = 0.0f64;
                                    'port_c_scope_31810: {
                                        m1 = 0 as ::core::ffi::c_int;
                                        while m1
                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_32414: {
                                                sum1 += *(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m1 + 1 as ::core::ffi::c_int) as isize);
                                            }
                                            m1 += 1;
                                        }
                                    }
                                    if Ncut < sum1 {
                                        'port_c_scope_31813: {
                                            Eigen_lapack(
                                                a,
                                                ko,
                                                2 as ::core::ffi::c_int * l1
                                                    + 1 as ::core::ffi::c_int,
                                                2 as ::core::ffi::c_int * l1
                                                    + 1 as ::core::ffi::c_int,
                                            );
                                            toccpn[spin as usize] = 0.0f64;
                                            'port_c_scope_31816: {
                                                m1 = 0 as ::core::ffi::c_int;
                                                while m1
                                                    < 2 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_32350: {
                                                        toccpn[spin as usize] += *ko.offset(
                                                            (m1 + 1 as ::core::ffi::c_int) as isize,
                                                        );
                                                    }
                                                    m1 += 1;
                                                }
                                            }
                                            'port_c_scope_31817: {
                                                m1 = 0 as ::core::ffi::c_int;
                                                while m1
                                                    < 2 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_32323: {
                                                        *ko.offset(
                                                            (m1 + 1 as ::core::ffi::c_int) as isize,
                                                        ) = 0.0f64;
                                                    }
                                                    m1 += 1;
                                                }
                                            }
                                            if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_31984: {
                                                    m0 = 2 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                        - toccpn[spin as usize]
                                                            as ::core::ffi::c_int;
                                                    if m0 < 0 as ::core::ffi::c_int {
                                                        m0 = 0 as ::core::ffi::c_int;
                                                    }
                                                    'port_c_scope_32210: {
                                                        m1 = 2 as ::core::ffi::c_int * l1;
                                                        while m0 <= m1 {
                                                            'port_c_scope_32267: {
                                                                *ko.offset(
                                                                    (m1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = 1.0f64;
                                                            }
                                                            m1 -= 1;
                                                        }
                                                    }
                                                    if 0 as ::core::ffi::c_int
                                                        <= 2 as ::core::ffi::c_int * l1
                                                            - toccpn[spin as usize]
                                                                as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_32213: {
                                                            *ko.offset(
                                                                (2 as ::core::ffi::c_int * l1
                                                                    - toccpn[spin as usize]
                                                                        as ::core::ffi::c_int
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = toccpn[spin as usize]
                                                                - toccpn[spin as usize]
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                        }
                                                    }
                                                }
                                            } else if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                                == 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_31987: {
                                                    m0 = 2 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                        - toccpn[spin as usize]
                                                            as ::core::ffi::c_int;
                                                    if m0 < 0 as ::core::ffi::c_int {
                                                        m0 = 0 as ::core::ffi::c_int;
                                                    }
                                                    'port_c_scope_31990: {
                                                        m1 = 2 as ::core::ffi::c_int * l1;
                                                        while m0 <= m1 {
                                                            'port_c_scope_32153: {
                                                                *ko.offset(
                                                                    (m1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = 1.0f64;
                                                            }
                                                            m1 -= 1;
                                                        }
                                                    }
                                                    if 0 as ::core::ffi::c_int
                                                        <= 2 as ::core::ffi::c_int * l1
                                                            - toccpn[spin as usize]
                                                                as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_32099: {
                                                            *ko.offset(
                                                                (2 as ::core::ffi::c_int * l1
                                                                    - toccpn[spin as usize]
                                                                        as ::core::ffi::c_int
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = toccpn[spin as usize]
                                                                - toccpn[spin as usize]
                                                                    as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                        }
                                                    }
                                                    m1 = 2 as ::core::ffi::c_int * l1
                                                        - toccpn[spin as usize]
                                                            as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int;
                                                    m2 = 2 as ::core::ffi::c_int * l1
                                                        - toccpn[spin as usize]
                                                            as ::core::ffi::c_int
                                                        + 2 as ::core::ffi::c_int;
                                                    if 1 as ::core::ffi::c_int <= m1
                                                        && m1
                                                            <= 2 as ::core::ffi::c_int * l1
                                                                + 1 as ::core::ffi::c_int
                                                        && 1 as ::core::ffi::c_int <= m2
                                                        && m2
                                                            <= 2 as ::core::ffi::c_int * l1
                                                                + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_31996: {
                                                            tmp1 = *ko.offset(m1 as isize);
                                                            tmp2 = *ko.offset(m2 as isize);
                                                            *ko.offset(m1 as isize) = tmp2;
                                                            *ko.offset(m2 as isize) = tmp1;
                                                        }
                                                    }
                                                }
                                            }
                                            'port_c_scope_31819: {
                                                m1 = 0 as ::core::ffi::c_int;
                                                while m1
                                                    < 2 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_31823: {
                                                        'port_c_scope_31824: {
                                                            m2 = 0 as ::core::ffi::c_int;
                                                            while m2
                                                                < 2 as ::core::ffi::c_int * l1
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_31828: {
                                                                    sum1 = 0.0f64;
                                                                    'port_c_scope_31830: {
                                                                        m3 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while m3
                                                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_31898: {
                                                                                sum1
                                                                                    += *(*a.offset((m1 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset((m3 + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *ko.offset((m3 + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*a.offset((m2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset((m3 + 1 as ::core::ffi::c_int) as isize);
                                                                            }
                                                                            m3 += 1;
                                                                        }
                                                                    }
                                                                    to1 = *(*(*trans_index
                                                                        .offset(l1 as isize))
                                                                    .offset(mul1 as isize))
                                                                    .offset(m1 as isize);
                                                                    to2 = *(*(*trans_index
                                                                        .offset(l1 as isize))
                                                                    .offset(mul1 as isize))
                                                                    .offset(m2 as isize);
                                                                    *(*(*(*(*CGlobals::DM_onsite
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(to1 as isize))
                                                                    .offset(to2 as isize) = sum1;
                                                                }
                                                                m2 += 1;
                                                            }
                                                        }
                                                    }
                                                    m1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                    l1 += 1;
                }
            }
        }
    }
    'port_c_scope_31682: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_31736: {
                'port_c_scope_31737: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_31753: {
                            free(*(*trans_index.offset(l1 as isize)).offset(mul1 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        mul1 += 1;
                    }
                }
                free(*trans_index.offset(l1 as isize) as *mut ::core::ffi::c_void);
            }
            l1 += 1;
        }
    }
    free(trans_index as *mut ::core::ffi::c_void);
    'port_c_scope_31684: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_31704: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Induce_Orbital_Polarization_Together(mut Mc_AN: ::core::ffi::c_int) {
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m0: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut m3: ::core::ffi::c_int = 0;
    let mut trans_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut toccpn: ::core::ffi::c_double = 0.;
    let mut Ncut: ::core::ffi::c_double = 0.3f64;
    let mut Ns: ::core::ffi::c_int = 0;
    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        spinmax = 0 as ::core::ffi::c_int;
    } else {
        spinmax = 1 as ::core::ffi::c_int;
    }
    trans_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_30539: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_31521: {
                let fresh5 = &raw mut *trans_index.offset(l1 as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_31523: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_31527: {
                            let fresh6 =
                                &raw mut *(*trans_index.offset(l1 as isize)).offset(mul1 as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Ns = 4 as ::core::ffi::c_int * 4 as ::core::ffi::c_int * 2 as ::core::ffi::c_int
        + 1 as ::core::ffi::c_int;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_30542: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_31448: {
                let fresh7 = &raw mut *a.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ns as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_31450: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ns {
                        *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut ::core::ffi::c_double;
    to1 = 0 as ::core::ffi::c_int;
    'port_c_scope_30545: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
            'port_c_scope_31359: {
                'port_c_scope_31360: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1
                        < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize)).offset(l1 as isize)
                    {
                        'port_c_scope_31364: {
                            'port_c_scope_31365: {
                                m1 = 0 as ::core::ffi::c_int;
                                while m1 < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int {
                                    'port_c_scope_31369: {
                                        *(*(*trans_index.offset(l1 as isize))
                                            .offset(mul1 as isize))
                                        .offset(m1 as isize) = to1;
                                        to1 += 1;
                                    }
                                    m1 += 1;
                                }
                            }
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    if *CGlobals::OrbPol_flag.offset(Gc_AN as isize) != 0 as ::core::ffi::c_int {
        'port_c_scope_30661: {
            mul1 = 0 as ::core::ffi::c_int;
            'port_c_scope_30663: {
                l1 = 2 as ::core::ffi::c_int;
                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                    'port_c_scope_30667: {
                        k = 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int;
                        'port_c_scope_30669: {
                            m1 = 0 as ::core::ffi::c_int;
                            while m1 < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int {
                                'port_c_scope_31123: {
                                    'port_c_scope_31124: {
                                        m2 = 0 as ::core::ffi::c_int;
                                        while m2
                                            < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_31128: {
                                                to1 = *(*(*trans_index.offset(l1 as isize))
                                                    .offset(mul1 as isize))
                                                .offset(m1 as isize);
                                                to2 = *(*(*trans_index.offset(l1 as isize))
                                                    .offset(mul1 as isize))
                                                .offset(m2 as isize);
                                                *(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize) =
                                                    *(*(*(*(*(*CGlobals::DM.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(to1 as isize))
                                                    .offset(to2 as isize)
                                                        + rnd(1.0e-13f64);
                                                *(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ) = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-13f64);
                                                *(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ) = rnd(1.0e-13f64);
                                                *(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize) =
                                                    rnd(1.0e-13f64);
                                            }
                                            m2 += 1;
                                        }
                                    }
                                }
                                m1 += 1;
                            }
                        }
                        sum1 = 0.0f64;
                        'port_c_scope_30671: {
                            m1 = 0 as ::core::ffi::c_int;
                            while m1 < 2 as ::core::ffi::c_int * k {
                                'port_c_scope_31089: {
                                    sum1 += *(*a.offset((m1 + 1 as ::core::ffi::c_int) as isize))
                                        .offset((m1 + 1 as ::core::ffi::c_int) as isize);
                                }
                                m1 += 1;
                            }
                        }
                        if Ncut < sum1 {
                            'port_c_scope_30674: {
                                Eigen_lapack(
                                    a,
                                    ko,
                                    2 as ::core::ffi::c_int * k,
                                    2 as ::core::ffi::c_int * k,
                                );
                                toccpn = 0.0f64;
                                'port_c_scope_30677: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_31040: {
                                            toccpn +=
                                                *ko.offset((m1 + 1 as ::core::ffi::c_int) as isize);
                                        }
                                        m1 += 1;
                                    }
                                }
                                'port_c_scope_30678: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_31016: {
                                            *ko.offset((m1 + 1 as ::core::ffi::c_int) as isize) =
                                                0.0f64;
                                        }
                                        m1 += 1;
                                    }
                                }
                                if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                    == 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_30902: {
                                        m0 = 4 as ::core::ffi::c_int * l1 + 2 as ::core::ffi::c_int
                                            - toccpn as ::core::ffi::c_int;
                                        if m0 < 0 as ::core::ffi::c_int {
                                            m0 = 0 as ::core::ffi::c_int;
                                        }
                                        'port_c_scope_30916: {
                                            m1 = 4 as ::core::ffi::c_int * l1
                                                + 1 as ::core::ffi::c_int;
                                            while m0 <= m1 {
                                                'port_c_scope_30960: {
                                                    *ko.offset(
                                                        (m1 + 1 as ::core::ffi::c_int) as isize,
                                                    ) = 1.0f64;
                                                }
                                                m1 -= 1;
                                            }
                                        }
                                        if 0 as ::core::ffi::c_int
                                            <= 4 as ::core::ffi::c_int * l1
                                                + 1 as ::core::ffi::c_int
                                                - toccpn as ::core::ffi::c_int
                                        {
                                            'port_c_scope_30919: {
                                                *ko.offset(
                                                    (4 as ::core::ffi::c_int * l1
                                                        - toccpn as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ) = toccpn
                                                    - toccpn as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                            }
                                        }
                                    }
                                } else if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                    == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_30905: {}
                                }
                                'port_c_scope_30680: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_30684: {
                                            'port_c_scope_30685: {
                                                m2 = 0 as ::core::ffi::c_int;
                                                while m2 < 2 as ::core::ffi::c_int * k {
                                                    'port_c_scope_30689: {
                                                        sum1 = 0.0f64;
                                                        'port_c_scope_30691: {
                                                            m3 = 0 as ::core::ffi::c_int;
                                                            while m3 < 2 as ::core::ffi::c_int * k {
                                                                'port_c_scope_30825: {
                                                                    sum1 += *(*a.offset(
                                                                        (m1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) * *ko.offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) * *(*a.offset(
                                                                        (m2 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                }
                                                                m3 += 1;
                                                            }
                                                        }
                                                        to1 = *(*(*trans_index
                                                            .offset(l1 as isize))
                                                        .offset(mul1 as isize))
                                                        .offset((m1 % k) as isize);
                                                        to2 = *(*(*trans_index
                                                            .offset(l1 as isize))
                                                        .offset(mul1 as isize))
                                                        .offset((m2 % k) as isize);
                                                        if m1 / k == 0 as ::core::ffi::c_int
                                                            && m2 / k == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_30696: {
                                                                *(*(*(*(*CGlobals::DM_onsite
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(to1 as isize))
                                                                .offset(to2 as isize) = sum1;
                                                            }
                                                        } else if m1 / k == 1 as ::core::ffi::c_int
                                                            && m2 / k == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_30699: {
                                                                *(*(*(*(*CGlobals::DM_onsite
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(to1 as isize))
                                                                .offset(to2 as isize) = sum1;
                                                            }
                                                        }
                                                    }
                                                    m2 += 1;
                                                }
                                            }
                                        }
                                        m1 += 1;
                                    }
                                }
                            }
                        }
                    }
                    l1 += 1;
                }
            }
        }
    }
    'port_c_scope_30547: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_30601: {
                'port_c_scope_30602: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_30618: {
                            free(*(*trans_index.offset(l1 as isize)).offset(mul1 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        mul1 += 1;
                    }
                }
                free(*trans_index.offset(l1 as isize) as *mut ::core::ffi::c_void);
            }
            l1 += 1;
        }
    }
    free(trans_index as *mut ::core::ffi::c_void);
    'port_c_scope_30549: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_30569: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Induce_NC_Orbital_Polarization(mut Mc_AN: ::core::ffi::c_int) {
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m0: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut m3: ::core::ffi::c_int = 0;
    let mut trans_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut a: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut toccpn: ::core::ffi::c_double = 0.;
    let mut Ncut: ::core::ffi::c_double = 0.3f64;
    let mut Ns: ::core::ffi::c_int = 0;
    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
    trans_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_29099: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_30400: {
                let fresh2 = &raw mut *trans_index.offset(l1 as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_30402: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_30406: {
                            let fresh3 =
                                &raw mut *(*trans_index.offset(l1 as isize)).offset(mul1 as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    Ns = 4 as ::core::ffi::c_int * 4 as ::core::ffi::c_int * 2 as ::core::ffi::c_int
        + 1 as ::core::ffi::c_int;
    a = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(Ns as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_29102: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_30352: {
                let fresh4 = &raw mut *a.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ns as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut ::core::ffi::c_double;
    to1 = 0 as ::core::ffi::c_int;
    'port_c_scope_29105: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
            'port_c_scope_30263: {
                'port_c_scope_30264: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1
                        < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize)).offset(l1 as isize)
                    {
                        'port_c_scope_30268: {
                            'port_c_scope_30269: {
                                m1 = 0 as ::core::ffi::c_int;
                                while m1 < 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int {
                                    'port_c_scope_30273: {
                                        *(*(*trans_index.offset(l1 as isize))
                                            .offset(mul1 as isize))
                                        .offset(m1 as isize) = to1;
                                        to1 += 1;
                                    }
                                    m1 += 1;
                                }
                            }
                        }
                        mul1 += 1;
                    }
                }
            }
            l1 += 1;
        }
    }
    if *CGlobals::OrbPol_flag.offset(Gc_AN as isize) != 0 as ::core::ffi::c_int {
        'port_c_scope_29221: {
            mul1 = 0 as ::core::ffi::c_int;
            'port_c_scope_29223: {
                l1 = 2 as ::core::ffi::c_int;
                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                    'port_c_scope_29227: {
                        k = 2 as ::core::ffi::c_int * l1 + 1 as ::core::ffi::c_int;
                        'port_c_scope_29229: {
                            m1 = 0 as ::core::ffi::c_int;
                            while m1 < k {
                                'port_c_scope_29796: {
                                    'port_c_scope_29797: {
                                        m2 = 0 as ::core::ffi::c_int;
                                        while m2 < k {
                                            'port_c_scope_29801: {
                                                to1 = *(*(*trans_index.offset(l1 as isize))
                                                    .offset(mul1 as isize))
                                                .offset(m1 as isize);
                                                to2 = *(*(*trans_index.offset(l1 as isize))
                                                    .offset(mul1 as isize))
                                                .offset(m2 as isize);
                                                (*(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize))
                                                .r = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to2 as isize))
                                                .offset(to1 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize))
                                                .i = *(*(*(*(*(*CGlobals::iDM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .i = *(*(*(*(*(*CGlobals::iDM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (m2 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .i = *(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to1 as isize))
                                                .offset(to2 as isize)
                                                    + rnd(1.0e-12f64);
                                                (*(*a.offset(
                                                    (m1 + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((m2 + 1 as ::core::ffi::c_int) as isize))
                                                .i = -*(*(*(*(*(*CGlobals::DM
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(to2 as isize))
                                                .offset(to1 as isize)
                                                    + rnd(1.0e-12f64);
                                            }
                                            m2 += 1;
                                        }
                                    }
                                }
                                m1 += 1;
                            }
                        }
                        tmp1 = 0.0f64;
                        'port_c_scope_29231: {
                            m1 = 0 as ::core::ffi::c_int;
                            while m1 < 2 as ::core::ffi::c_int * k {
                                'port_c_scope_29761: {
                                    tmp1 += (*(*a.offset((m1 + 1 as ::core::ffi::c_int) as isize))
                                        .offset((m1 + 1 as ::core::ffi::c_int) as isize))
                                    .r;
                                }
                                m1 += 1;
                            }
                        }
                        if Ncut < tmp1 {
                            'port_c_scope_29234: {
                                EigenBand_lapack(
                                    a,
                                    ko,
                                    2 as ::core::ffi::c_int * k,
                                    2 as ::core::ffi::c_int * k,
                                    1 as ::core::ffi::c_int,
                                );
                                toccpn = 0.0f64;
                                'port_c_scope_29237: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_29710: {
                                            toccpn +=
                                                *ko.offset((m1 + 1 as ::core::ffi::c_int) as isize);
                                        }
                                        m1 += 1;
                                    }
                                }
                                'port_c_scope_29238: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_29686: {
                                            *ko.offset((m1 + 1 as ::core::ffi::c_int) as isize) =
                                                0.0f64;
                                        }
                                        m1 += 1;
                                    }
                                }
                                if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                    == 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29570: {
                                        m0 = 4 as ::core::ffi::c_int * l1 + 2 as ::core::ffi::c_int
                                            - toccpn as ::core::ffi::c_int;
                                        if m0 < 0 as ::core::ffi::c_int {
                                            m0 = 0 as ::core::ffi::c_int;
                                        }
                                        'port_c_scope_29584: {
                                            m1 = 4 as ::core::ffi::c_int * l1
                                                + 1 as ::core::ffi::c_int;
                                            while m0 <= m1 {
                                                'port_c_scope_29630: {
                                                    *ko.offset(
                                                        (m1 + 1 as ::core::ffi::c_int) as isize,
                                                    ) = 1.0f64;
                                                }
                                                m1 -= 1;
                                            }
                                        }
                                        if 0 as ::core::ffi::c_int
                                            <= 4 as ::core::ffi::c_int * l1
                                                + 1 as ::core::ffi::c_int
                                                - toccpn as ::core::ffi::c_int
                                        {
                                            'port_c_scope_29587: {
                                                *ko.offset(
                                                    (4 as ::core::ffi::c_int * l1
                                                        + 1 as ::core::ffi::c_int
                                                        - toccpn as ::core::ffi::c_int
                                                        + 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ) = toccpn
                                                    - toccpn as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                            }
                                        }
                                    }
                                } else if *CGlobals::OrbPol_flag.offset(Gc_AN as isize)
                                    == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29573: {}
                                }
                                'port_c_scope_29240: {
                                    m1 = 0 as ::core::ffi::c_int;
                                    while m1 < 2 as ::core::ffi::c_int * k {
                                        'port_c_scope_29244: {
                                            'port_c_scope_29245: {
                                                m2 = 0 as ::core::ffi::c_int;
                                                while m2 < 2 as ::core::ffi::c_int * k {
                                                    'port_c_scope_29249: {
                                                        sum1.r = 0.0f64;
                                                        sum1.i = 0.0f64;
                                                        'port_c_scope_29252: {
                                                            m3 = 0 as ::core::ffi::c_int;
                                                            while m3 < 2 as ::core::ffi::c_int * k {
                                                                'port_c_scope_29374: {
                                                                    sum1.r += ((*(*a.offset(
                                                                        (m1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r * (*(*a
                                                                        .offset(
                                                                        (m2 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r + (*(*a
                                                                        .offset(
                                                                        (m1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i * (*(*a
                                                                        .offset(
                                                                        (m2 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i) * *ko.offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                    sum1.i += (-(*(*a.offset(
                                                                        (m1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r * (*(*a
                                                                        .offset(
                                                                        (m2 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i + (*(*a
                                                                        .offset(
                                                                        (m1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i * (*(*a
                                                                        .offset(
                                                                        (m2 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r) * *ko.offset(
                                                                        (m3 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    );
                                                                }
                                                                m3 += 1;
                                                            }
                                                        }
                                                        to1 = *(*(*trans_index
                                                            .offset(l1 as isize))
                                                        .offset(mul1 as isize))
                                                        .offset((m1 % k) as isize);
                                                        to2 = *(*(*trans_index
                                                            .offset(l1 as isize))
                                                        .offset(mul1 as isize))
                                                        .offset((m2 % k) as isize);
                                                        (*(*(*(*(*(*CGlobals::NC_OcpN
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset((m1 / k) as isize))
                                                        .offset((m2 / k) as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(to2 as isize))
                                                        .offset(to1 as isize))
                                                        .r = sum1.r;
                                                        (*(*(*(*(*(*CGlobals::NC_OcpN
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset((m1 / k) as isize))
                                                        .offset((m2 / k) as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(to2 as isize))
                                                        .offset(to1 as isize))
                                                        .i = sum1.i;
                                                    }
                                                    m2 += 1;
                                                }
                                            }
                                        }
                                        m1 += 1;
                                    }
                                }
                            }
                        }
                    }
                    l1 += 1;
                }
            }
        }
    }
    'port_c_scope_29107: {
        l1 = 0 as ::core::ffi::c_int;
        while l1 < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_29161: {
                'port_c_scope_29162: {
                    mul1 = 0 as ::core::ffi::c_int;
                    while mul1 < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_29178: {
                            free(*(*trans_index.offset(l1 as isize)).offset(mul1 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        mul1 += 1;
                    }
                }
                free(*trans_index.offset(l1 as isize) as *mut ::core::ffi::c_void);
            }
            l1 += 1;
        }
    }
    free(trans_index as *mut ::core::ffi::c_void);
    'port_c_scope_29109: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_29129: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn make_v_eff(
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut dUele: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Snd_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array0: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut Uvalue: ::core::ffi::c_double = 0.;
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
    Snd_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_27923: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_28683: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_28687: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= CGlobals::SpinP_switch {
                        'port_c_scope_28711: {
                            to1 = 0 as ::core::ffi::c_int;
                            'port_c_scope_28713: {
                                l1 = 0 as ::core::ffi::c_int;
                                while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                                    'port_c_scope_28717: {
                                        'port_c_scope_28718: {
                                            mul1 = 0 as ::core::ffi::c_int;
                                            while mul1
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                    .offset(l1 as isize)
                                            {
                                                'port_c_scope_28722: {
                                                    'port_c_scope_28723: {
                                                        m1 = 0 as ::core::ffi::c_int;
                                                        while m1
                                                            < 2 as ::core::ffi::c_int * l1
                                                                + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_28727: {
                                                                to2 = 0 as ::core::ffi::c_int;
                                                                'port_c_scope_28729: {
                                                                    l2 = 0 as ::core::ffi::c_int;
                                                                    while l2
                                                                        <= *CGlobals::Spe_MaxL_Basis
                                                                            .offset(wan1 as isize)
                                                                    {
                                                                        'port_c_scope_28737: {
                                                                            'port_c_scope_28738: {
                                                                                mul2 = 0 as ::core::ffi::c_int;
                                                                                while mul2
                                                                                    < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                                                                        .offset(l2 as isize)
                                                                                {
                                                                                    'port_c_scope_28742: {
                                                                                        'port_c_scope_28743: {
                                                                                            m2 = 0 as ::core::ffi::c_int;
                                                                                            while m2
                                                                                                < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_28747: {
                                                                                                    if l1 == l2 && mul1 == mul2 {
                                                                                                        Uvalue = *(*(*CGlobals::Hub_U_Basis.offset(wan1 as isize))
                                                                                                            .offset(l1 as isize))
                                                                                                            .offset(mul1 as isize);
                                                                                                    } else {
                                                                                                        Uvalue = 0.0f64;
                                                                                                    }
                                                                                                    if to1 == to2 {
                                                                                                        'port_c_scope_28755: {
                                                                                                            *(*(*(*CGlobals::v_eff.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(to1 as isize))
                                                                                                                .offset(to2 as isize) = Uvalue
                                                                                                                * (0.5f64
                                                                                                                    - *(*(*(*(*CGlobals::DM_onsite
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(spin as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset(to1 as isize))
                                                                                                                        .offset(to2 as isize));
                                                                                                        }
                                                                                                    } else {
                                                                                                        'port_c_scope_28756: {
                                                                                                            *(*(*(*CGlobals::v_eff.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(to1 as isize))
                                                                                                                .offset(to2 as isize) = Uvalue
                                                                                                                * (0.0f64
                                                                                                                    - *(*(*(*(*CGlobals::DM_onsite
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset(spin as isize))
                                                                                                                        .offset(Mc_AN as isize))
                                                                                                                        .offset(to1 as isize))
                                                                                                                        .offset(to2 as isize));
                                                                                                        }
                                                                                                    }
                                                                                                    to2 += 1;
                                                                                                }
                                                                                                m2 += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    mul2 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        l2 += 1;
                                                                    }
                                                                }
                                                                to1 += 1;
                                                            }
                                                            m1 += 1;
                                                        }
                                                    }
                                                }
                                                mul1 += 1;
                                            }
                                        }
                                    }
                                    l1 += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_27924: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_28429: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_28434: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_28506: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_28517: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_28553: {
                                            'port_c_scope_28554: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_28558: {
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
                                                        size1 += tno1 * tno1;
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                                *Snd_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_28507: {
                                *Snd_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_28456: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_28457: {
                                *Rcv_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_27926: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_27946: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_27951: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_28195: {
                                size1 = *Snd_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_28199: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_28231: {
                                            'port_c_scope_28232: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_28236: {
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
                                                        'port_c_scope_28241: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_28245: {
                                                                    'port_c_scope_28246: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno1 {
                                                                            'port_c_scope_28250: {
                                                                                *tmp_array.offset(num as isize) = *(*(*(*CGlobals::v_eff
                                                                                    .offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_27984: {
                                size2 = *Rcv_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_27989: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_28001: {
                                            Mc_AN = *CGlobals::F_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_28003: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_28007: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_28012: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_28016: {
                                                                    'port_c_scope_28017: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno1 {
                                                                            'port_c_scope_28021: {
                                                                                *(*(*(*CGlobals::v_eff.offset(k as isize)).offset(Mc_AN as isize))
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
                                                    n += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_27956: {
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
    free(Snd_Size as *mut ::core::ffi::c_void);
    free(Rcv_Size as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn make_NC_v_eff(
    mut SCF_iter: ::core::ffi::c_int,
    mut SucceedReadingDMfile: ::core::ffi::c_int,
    mut dUele: ::core::ffi::c_double,
    mut ECE: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut to2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut mul2: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut s3: ::core::ffi::c_int = 0;
    let mut s4: ::core::ffi::c_int = 0;
    let mut Snd_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array0: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut Uvalue: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndn: [::core::ffi::c_double; 2] = [0.; 2];
    let mut theta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut phi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nup0: ::core::ffi::c_double = 0.;
    let mut Ndn0: ::core::ffi::c_double = 0.;
    let mut A: ::core::ffi::c_double = 0.;
    let mut B: ::core::ffi::c_double = 0.;
    let mut C: ::core::ffi::c_double = 0.;
    let mut L: ::core::ffi::c_double = 0.;
    let mut Lx: ::core::ffi::c_double = 0.;
    let mut Ly: ::core::ffi::c_double = 0.;
    let mut Lz: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut Bx: ::core::ffi::c_double = 0.;
    let mut By: ::core::ffi::c_double = 0.;
    let mut Bz: ::core::ffi::c_double = 0.;
    let mut lx: ::core::ffi::c_double = 0.;
    let mut ly: ::core::ffi::c_double = 0.;
    let mut lz: ::core::ffi::c_double = 0.;
    let mut sx: ::core::ffi::c_double = 0.;
    let mut sy: ::core::ffi::c_double = 0.;
    let mut sz: ::core::ffi::c_double = 0.;
    let mut My_Ucs: ::core::ffi::c_double = 0.;
    let mut My_Uzs: ::core::ffi::c_double = 0.;
    let mut My_Uzo: ::core::ffi::c_double = 0.;
    let mut theta0: ::core::ffi::c_double = 0.;
    let mut phi0: ::core::ffi::c_double = 0.;
    let mut TN: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut dTN: [[[[dcomplex; 2]; 2]; 2]; 2] = [[[[dcomplex { r: 0., i: 0. }; 2]; 2]; 2]; 2];
    let mut TN0: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut U: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut dSx: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut dSy: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut dSz: [[dcomplex; 2]; 2] = [[dcomplex { r: 0., i: 0. }; 2]; 2];
    let mut csum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut csum2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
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
    Snd_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    My_Ucs = 0.0f64;
    My_Uzs = 0.0f64;
    My_Uzo = 0.0f64;
    'port_c_scope_13829: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15114: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                to1 = 0 as ::core::ffi::c_int;
                'port_c_scope_15119: {
                    l1 = 0 as ::core::ffi::c_int;
                    while l1 <= *CGlobals::Spe_MaxL_Basis.offset(wan1 as isize) {
                        'port_c_scope_26615: {
                            'port_c_scope_26616: {
                                mul1 = 0 as ::core::ffi::c_int;
                                while mul1
                                    < *(*CGlobals::Spe_Num_Basis.offset(wan1 as isize))
                                        .offset(l1 as isize)
                                {
                                    'port_c_scope_26620: {
                                        'port_c_scope_26621: {
                                            m1 = 0 as ::core::ffi::c_int;
                                            while m1
                                                < 2 as ::core::ffi::c_int * l1
                                                    + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_26625: {
                                                    to2 = 0 as ::core::ffi::c_int;
                                                    'port_c_scope_26627: {
                                                        l2 = 0 as ::core::ffi::c_int;
                                                        while l2
                                                            <= *CGlobals::Spe_MaxL_Basis
                                                                .offset(wan1 as isize)
                                                        {
                                                            'port_c_scope_26635: {
                                                                'port_c_scope_26636: {
                                                                    mul2 = 0 as ::core::ffi::c_int;
                                                                    while mul2
                                                                        < *(*CGlobals::Spe_Num_Basis
                                                                            .offset(wan1 as isize))
                                                                        .offset(l2 as isize)
                                                                    {
                                                                        'port_c_scope_26640: {
                                                                            'port_c_scope_26641: {
                                                                                m2 = 0 as ::core::ffi::c_int;
                                                                                while m2
                                                                                    < 2 as ::core::ffi::c_int * l2 + 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_26645: {
                                                                                        if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {
                                                                                            'port_c_scope_26652: {
                                                                                                if l1 == l2 && mul1 == mul2 {
                                                                                                    Uvalue = *(*(*CGlobals::Hub_U_Basis.offset(wan1 as isize))
                                                                                                        .offset(l1 as isize))
                                                                                                        .offset(mul1 as isize);
                                                                                                } else {
                                                                                                    Uvalue = 0.0f64;
                                                                                                }
                                                                                                if to1 == to2 {
                                                                                                    'port_c_scope_26841: {
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.5f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.5f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                    }
                                                                                                } else {
                                                                                                    'port_c_scope_26842: {
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .r = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .r);
                                                                                                        (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(to1 as isize))
                                                                                                            .offset(to2 as isize))
                                                                                                            .i = Uvalue
                                                                                                            * (0.0f64
                                                                                                                - (*(*(*(*(*(*CGlobals::NC_OcpN
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                                    .offset(Mc_AN as isize))
                                                                                                                    .offset(to2 as isize))
                                                                                                                    .offset(to1 as isize))
                                                                                                                    .i);
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            'port_c_scope_26653: {
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .r = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .i = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .r = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .i = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .r = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .i = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .r = 0.0f64;
                                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(to1 as isize))
                                                                                                    .offset(to2 as isize))
                                                                                                    .i = 0.0f64;
                                                                                            }
                                                                                        }
                                                                                        to2 += 1;
                                                                                    }
                                                                                    m2 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        mul2 += 1;
                                                                    }
                                                                }
                                                            }
                                                            l2 += 1;
                                                        }
                                                    }
                                                    to1 += 1;
                                                }
                                                m1 += 1;
                                            }
                                        }
                                    }
                                    mul1 += 1;
                                }
                            }
                        }
                        l1 += 1;
                    }
                }
                if CGlobals::Constraint_NCS_switch == 1 as ::core::ffi::c_int
                    && *CGlobals::Constraint_SpinAngle.offset(Gc_AN as isize)
                        == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_24751: {
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        'port_c_scope_24760: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_26235: {
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                }
                                i += 1;
                            }
                        }
                        EulerAngle_Spin(
                            1 as ::core::ffi::c_int,
                            TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .i,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .i,
                            &raw mut Nup as *mut ::core::ffi::c_double,
                            &raw mut Ndn as *mut ::core::ffi::c_double,
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        sit = sin(0.5f64 * *CGlobals::InitAngle0_Spin.offset(Gc_AN as isize));
                        cot = cos(0.5f64 * *CGlobals::InitAngle0_Spin.offset(Gc_AN as isize));
                        sip = sin(0.5f64 * *CGlobals::InitAngle1_Spin.offset(Gc_AN as isize));
                        cop = cos(0.5f64 * *CGlobals::InitAngle1_Spin.offset(Gc_AN as isize));
                        U[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            cop * cot;
                        U[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            sip * cot;
                        U[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            cop * sit;
                        U[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            -sip * sit;
                        U[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            -cop * sit;
                        U[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            -sip * sit;
                        U[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            cop * cot;
                        U[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            -sip * cot;
                        TN0[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN0[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (-U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .i
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (-U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (-U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .i
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (-U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        Calc_dTN(
                            CGlobals::Constraint_NCS_switch,
                            &raw mut TN as *mut [dcomplex; 2],
                            &raw mut dTN as *mut [[[dcomplex; 2]; 2]; 2],
                            &raw mut U as *mut [dcomplex; 2],
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        'port_c_scope_24783: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_24895: {
                                    'port_c_scope_24896: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_24900: {
                                                if i == j {
                                                    'port_c_scope_24903: {
                                                        'port_c_scope_24904: {
                                                            s1 = 0 as ::core::ffi::c_int;
                                                            while s1 < 2 as ::core::ffi::c_int {
                                                                'port_c_scope_24908: {
                                                                    'port_c_scope_24909: {
                                                                        s2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while s2 < 2
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_24913: {
                                                                                csum1 = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                'port_c_scope_24915: {
                                                                                    s3 = 0 as ::core::ffi::c_int;
                                                                                    while s3 < 2 as ::core::ffi::c_int {
                                                                                        'port_c_scope_24983: {
                                                                                            'port_c_scope_24984: {
                                                                                                s4 = 0 as ::core::ffi::c_int;
                                                                                                while s4 < 2 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_24988: {
                                                                                                        if s1 == s3 && s2 == s4 {
                                                                                                            'port_c_scope_24991: {
                                                                                                                ctmp1.r = TN[s3 as usize][s4 as usize].r
                                                                                                                    - TN0[s3 as usize][s4 as usize].r;
                                                                                                                ctmp1.i = TN[s3 as usize][s4 as usize].i
                                                                                                                    - TN0[s3 as usize][s4 as usize].i;
                                                                                                                ctmp2.r = 1.0f64
                                                                                                                    - dTN[s1 as usize][s2 as usize][s4 as usize][s3 as usize].r;
                                                                                                                ctmp2.i = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .i;
                                                                                                                csum1.r += ctmp1.r * ctmp2.r - ctmp1.i * ctmp2.i;
                                                                                                                csum1.i += ctmp1.r * ctmp2.i + ctmp1.i * ctmp2.r;
                                                                                                            }
                                                                                                        } else {
                                                                                                            'port_c_scope_24992: {
                                                                                                                ctmp1.r = TN[s3 as usize][s4 as usize].r
                                                                                                                    - TN0[s3 as usize][s4 as usize].r;
                                                                                                                ctmp1.i = TN[s3 as usize][s4 as usize].i
                                                                                                                    - TN0[s3 as usize][s4 as usize].i;
                                                                                                                ctmp2.r = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .r;
                                                                                                                ctmp2.i = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .i;
                                                                                                                csum1.r += ctmp1.r * ctmp2.r - ctmp1.i * ctmp2.i;
                                                                                                                csum1.i += ctmp1.r * ctmp2.i + ctmp1.i * ctmp2.r;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    s4 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        s3 += 1;
                                                                                    }
                                                                                }
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .r += 2.0f64 * CGlobals::Constraint_NCS_V * csum1.r;
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .i += 2.0f64 * CGlobals::Constraint_NCS_V * csum1.i;
                                                                            }
                                                                            s2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                s1 += 1;
                                                            }
                                                        }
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
                        tmp1 = 0.0f64;
                        'port_c_scope_24785: {
                            s1 = 0 as ::core::ffi::c_int;
                            while s1 < 2 as ::core::ffi::c_int {
                                'port_c_scope_24797: {
                                    'port_c_scope_24798: {
                                        s2 = 0 as ::core::ffi::c_int;
                                        while s2 < 2 as ::core::ffi::c_int {
                                            'port_c_scope_24802: {
                                                ctmp1.r = TN[s1 as usize][s2 as usize].r
                                                    - TN0[s1 as usize][s2 as usize].r;
                                                ctmp1.i = TN[s1 as usize][s2 as usize].i
                                                    - TN0[s1 as usize][s2 as usize].i;
                                                tmp1 += ctmp1.r * ctmp1.r + ctmp1.i * ctmp1.i;
                                            }
                                            s2 += 1;
                                        }
                                    }
                                }
                                s1 += 1;
                            }
                        }
                        My_Ucs += CGlobals::Constraint_NCS_V * tmp1;
                    }
                }
                if CGlobals::Constraint_NCS_switch == 2 as ::core::ffi::c_int
                    && *CGlobals::Constraint_SpinAngle.offset(Gc_AN as isize)
                        == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_15519: {
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        'port_c_scope_16667: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_24373: {
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                }
                                i += 1;
                            }
                        }
                        EulerAngle_Spin(
                            1 as ::core::ffi::c_int,
                            TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .i,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .i,
                            &raw mut Nup as *mut ::core::ffi::c_double,
                            &raw mut Ndn as *mut ::core::ffi::c_double,
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        Nup0 = Nup[0 as ::core::ffi::c_int as usize];
                        Ndn0 = Ndn[0 as ::core::ffi::c_int as usize];
                        Nup[0 as ::core::ffi::c_int as usize] = 0.5f64
                            * (Nup0 + Ndn0 + *CGlobals::InitMagneticMoment.offset(Gc_AN as isize));
                        Ndn[0 as ::core::ffi::c_int as usize] = 0.5f64
                            * (Nup0 + Ndn0 - *CGlobals::InitMagneticMoment.offset(Gc_AN as isize));
                        sit = sin(0.5f64 * *CGlobals::InitAngle0_Spin.offset(Gc_AN as isize));
                        cot = cos(0.5f64 * *CGlobals::InitAngle0_Spin.offset(Gc_AN as isize));
                        sip = sin(0.5f64 * *CGlobals::InitAngle1_Spin.offset(Gc_AN as isize));
                        cop = cos(0.5f64 * *CGlobals::InitAngle1_Spin.offset(Gc_AN as isize));
                        U[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            cop * cot;
                        U[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            sip * cot;
                        U[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            cop * sit;
                        U[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            -sip * sit;
                        U[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            -cop * sit;
                        U[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            -sip * sit;
                        U[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            cop * cot;
                        U[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            -sip * cot;
                        TN0[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN0[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (-U[0 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .i
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (-U[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (-U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .i
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (-U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            Nup[0 as ::core::ffi::c_int as usize]
                                * (U[0 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r
                                    * U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                    + U[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i
                                        * U[0 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i)
                                + Ndn[0 as ::core::ffi::c_int as usize]
                                    * (U[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r
                                        * U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .r
                                        + U[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            .i
                                            * U[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                .i);
                        TN0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        Calc_dTN(
                            CGlobals::Constraint_NCS_switch,
                            &raw mut TN as *mut [dcomplex; 2],
                            &raw mut dTN as *mut [[[dcomplex; 2]; 2]; 2],
                            &raw mut U as *mut [dcomplex; 2],
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        'port_c_scope_16694: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_16808: {
                                    'port_c_scope_16809: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_16813: {
                                                if i == j {
                                                    'port_c_scope_16816: {
                                                        'port_c_scope_16817: {
                                                            s1 = 0 as ::core::ffi::c_int;
                                                            while s1 < 2 as ::core::ffi::c_int {
                                                                'port_c_scope_16821: {
                                                                    'port_c_scope_16822: {
                                                                        s2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while s2 < 2
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_16826: {
                                                                                csum1 = Complex(
                                                                                    0.0f64, 0.0f64,
                                                                                );
                                                                                'port_c_scope_16828: {
                                                                                    s3 = 0 as ::core::ffi::c_int;
                                                                                    while s3 < 2 as ::core::ffi::c_int {
                                                                                        'port_c_scope_16897: {
                                                                                            'port_c_scope_16898: {
                                                                                                s4 = 0 as ::core::ffi::c_int;
                                                                                                while s4 < 2 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_16902: {
                                                                                                        if s1 == s3 && s2 == s4 {
                                                                                                            'port_c_scope_16905: {
                                                                                                                ctmp1.r = TN[s3 as usize][s4 as usize].r
                                                                                                                    - TN0[s3 as usize][s4 as usize].r;
                                                                                                                ctmp1.i = TN[s3 as usize][s4 as usize].i
                                                                                                                    - TN0[s3 as usize][s4 as usize].i;
                                                                                                                ctmp2.r = 1.0f64
                                                                                                                    - dTN[s1 as usize][s2 as usize][s4 as usize][s3 as usize].r;
                                                                                                                ctmp2.i = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .i;
                                                                                                                csum1.r += ctmp1.r * ctmp2.r - ctmp1.i * ctmp2.i;
                                                                                                                csum1.i += ctmp1.r * ctmp2.i + ctmp1.i * ctmp2.r;
                                                                                                            }
                                                                                                        } else {
                                                                                                            'port_c_scope_16906: {
                                                                                                                ctmp1.r = TN[s3 as usize][s4 as usize].r
                                                                                                                    - TN0[s3 as usize][s4 as usize].r;
                                                                                                                ctmp1.i = TN[s3 as usize][s4 as usize].i
                                                                                                                    - TN0[s3 as usize][s4 as usize].i;
                                                                                                                ctmp2.r = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .r;
                                                                                                                ctmp2.i = -dTN[s1
                                                                                                                        as usize][s2 as usize][s4 as usize][s3 as usize]
                                                                                                                    .i;
                                                                                                                csum1.r += ctmp1.r * ctmp2.r - ctmp1.i * ctmp2.i;
                                                                                                                csum1.i += ctmp1.r * ctmp2.i + ctmp1.i * ctmp2.r;
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    s4 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        s3 += 1;
                                                                                    }
                                                                                }
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .r += 2.0f64 * CGlobals::Constraint_NCS_V * csum1.r;
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .i += 2.0f64 * CGlobals::Constraint_NCS_V * csum1.i;
                                                                            }
                                                                            s2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                s1 += 1;
                                                            }
                                                        }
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
                        tmp1 = 0.0f64;
                        'port_c_scope_16696: {
                            s1 = 0 as ::core::ffi::c_int;
                            while s1 < 2 as ::core::ffi::c_int {
                                'port_c_scope_16708: {
                                    'port_c_scope_16709: {
                                        s2 = 0 as ::core::ffi::c_int;
                                        while s2 < 2 as ::core::ffi::c_int {
                                            'port_c_scope_16713: {
                                                ctmp1.r = TN[s1 as usize][s2 as usize].r
                                                    - TN0[s1 as usize][s2 as usize].r;
                                                ctmp1.i = TN[s1 as usize][s2 as usize].i
                                                    - TN0[s1 as usize][s2 as usize].i;
                                                tmp1 += ctmp1.r * ctmp1.r + ctmp1.i * ctmp1.i;
                                            }
                                            s2 += 1;
                                        }
                                    }
                                }
                                s1 += 1;
                            }
                        }
                        My_Ucs += CGlobals::Constraint_NCS_V * tmp1;
                    }
                } else if CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                    && *CGlobals::Constraint_SpinAngle.offset(Gc_AN as isize)
                        == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_15522: {
                        theta0 = *CGlobals::InitAngle0_Spin.offset(Gc_AN as isize);
                        phi0 = *CGlobals::InitAngle1_Spin.offset(Gc_AN as isize);
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        'port_c_scope_15533: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_16266: {
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .r += (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .r;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[0 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [0 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                    TN[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        .i -= (*(*(*(*(*(*CGlobals::NC_OcpN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(Mc_AN as isize))
                                    .offset(i as isize))
                                    .offset(i as isize))
                                    .i;
                                }
                                i += 1;
                            }
                        }
                        EulerAngle_Spin(
                            1 as ::core::ffi::c_int,
                            TN[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .r,
                            TN[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                                .i,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .r,
                            TN[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
                                .i,
                            &raw mut Nup as *mut ::core::ffi::c_double,
                            &raw mut Ndn as *mut ::core::ffi::c_double,
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        dSx[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSx[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.5f64;
                        dSx[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.5f64;
                        dSx[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSx[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSx[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSx[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSx[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSy[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSy[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSy[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSy[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSy[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSy[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            -0.5f64;
                        dSy[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.5f64;
                        dSy[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSz[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.5f64;
                        dSz[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSz[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                            0.0f64;
                        dSz[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                            -0.5f64;
                        dSz[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSz[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSz[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        dSz[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                            0.0f64;
                        lx = sin(theta0) * cos(phi0);
                        ly = sin(theta0) * sin(phi0);
                        lz = cos(theta0);
                        Bx = -CGlobals::Mag_Field_Spin * lx;
                        By = -CGlobals::Mag_Field_Spin * ly;
                        Bz = -CGlobals::Mag_Field_Spin * lz;
                        sx = 0.5f64
                            * (TN[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                                .r
                                + TN[1 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .r);
                        sy = -0.5f64
                            * (TN[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                                .i
                                - TN[1 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize]
                                    .i);
                        sz = 0.5f64
                            * (TN[0 as ::core::ffi::c_int as usize]
                                [0 as ::core::ffi::c_int as usize]
                                .r
                                - TN[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    .r);
                        My_Uzs += sx * Bx + sy * By + sz * Bz;
                        'port_c_scope_15569: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_15573: {
                                    'port_c_scope_15574: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_15578: {
                                                if i == j {
                                                    'port_c_scope_15581: {
                                                        'port_c_scope_15582: {
                                                            s1 = 0 as ::core::ffi::c_int;
                                                            while s1 < 2 as ::core::ffi::c_int {
                                                                'port_c_scope_15586: {
                                                                    'port_c_scope_15587: {
                                                                        s2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while s2 < 2
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_15591: {
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .r
                                                                                    += Bx * dSx[s1 as usize][s2 as usize].r
                                                                                        + By * dSy[s1 as usize][s2 as usize].r
                                                                                        + Bz * dSz[s1 as usize][s2 as usize].r;
                                                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .i
                                                                                    += Bx * dSx[s1 as usize][s2 as usize].i
                                                                                        + By * dSy[s1 as usize][s2 as usize].i
                                                                                        + Bz * dSz[s1 as usize][s2 as usize].i;
                                                                            }
                                                                            s2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                s1 += 1;
                                                            }
                                                        }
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
                }
                if CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
                    && *CGlobals::Constraint_SpinAngle.offset(Gc_AN as isize)
                        == 1 as ::core::ffi::c_int
                {
                    'port_c_scope_15150: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                        theta0 = *CGlobals::InitAngle0_Orbital.offset(Gc_AN as isize);
                        phi0 = *CGlobals::InitAngle1_Orbital.offset(Gc_AN as isize);
                        lx = sin(theta0) * cos(phi0);
                        ly = sin(theta0) * sin(phi0);
                        lz = cos(theta0);
                        Lx = *(*CGlobals::Orbital_Moment_XYZ.offset(Gc_AN as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        Ly = *(*CGlobals::Orbital_Moment_XYZ.offset(Gc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        Lz = *(*CGlobals::Orbital_Moment_XYZ.offset(Gc_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        L = sqrt(Lx * Lx + Ly * Ly + Lz * Lz);
                        A = -0.5f64 * CGlobals::Mag_Field_Orbital * lx;
                        B = -0.5f64 * CGlobals::Mag_Field_Orbital * ly;
                        C = -0.5f64 * CGlobals::Mag_Field_Orbital * lz;
                        'port_c_scope_15166: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno0 {
                                'port_c_scope_15196: {
                                    'port_c_scope_15197: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < tno0 {
                                            'port_c_scope_15201: {
                                                tmp = A * *(*(*(*(*CGlobals::OLP_L
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize))
                                                .offset(j as isize)
                                                    + B * *(*(*(*(*CGlobals::OLP_L.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                    + C * *(*(*(*(*CGlobals::OLP_L.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(
                                                    0 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i += tmp;
                                                (*(*(*(*(*CGlobals::NC_v_eff.offset(
                                                    1 as ::core::ffi::c_int as isize,
                                                ))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize))
                                                .i += tmp;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        My_Uzo += A * Lx + B * Ly + C * Lz;
                    }
                }
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_Ucs as *const ::core::ffi::c_void,
        &raw mut tmp1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    *ECE.offset(9 as ::core::ffi::c_int as isize) = tmp1;
    MPI_Allreduce(
        &raw mut My_Uzs as *const ::core::ffi::c_void,
        &raw mut tmp1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    *ECE.offset(10 as ::core::ffi::c_int as isize) = tmp1;
    MPI_Allreduce(
        &raw mut My_Uzo as *const ::core::ffi::c_void,
        &raw mut tmp1 as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    *ECE.offset(11 as ::core::ffi::c_int as isize) = tmp1;
    'port_c_scope_13836: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_14760: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_14765: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_14837: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_14848: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_14891: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            size1 += tno1 * tno1;
                                        }
                                        n += 1;
                                    }
                                }
                                size1 = 8 as ::core::ffi::c_int * size1;
                                *Snd_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_14838: {
                                *Snd_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_14787: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_14788: {
                                *Rcv_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_13838: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_13858: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_13863: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_14317: {
                                size1 = *Snd_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_14321: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_14353: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            'port_c_scope_14358: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_14362: {
                                                        'port_c_scope_14363: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno1 {
                                                                'port_c_scope_14367: {
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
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
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        (*(*(*(*(*CGlobals::NC_v_eff
                                                                            .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .r;
                                                                    num += 1;
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        (*(*(*(*(*CGlobals::NC_v_eff
                                                                            .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(Mc_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .i;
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
                                        n += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_13897: {
                                size2 = *Rcv_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                Mc_AN = *CGlobals::F_TopMAN.offset(IDR as isize)
                                    - 1 as ::core::ffi::c_int;
                                'port_c_scope_13903: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize) {
                                        'port_c_scope_13915: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            'port_c_scope_13920: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_13924: {
                                                        'port_c_scope_13925: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno1 {
                                                                'port_c_scope_13929: {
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .r = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .i = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .r = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .i = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .r = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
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
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .i = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
                                                                    (*(*(*(*(*CGlobals::NC_v_eff
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .r = *tmp_array2
                                                                        .offset(num as isize);
                                                                    num += 1;
                                                                    (*(*(*(*(*CGlobals::NC_v_eff
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .i = *tmp_array2
                                                                        .offset(num as isize);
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
                                        n += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_13868: {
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
    free(Snd_Size as *mut ::core::ffi::c_void);
    free(Rcv_Size as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Output_Collinear_OcpN() {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut base: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut Ns: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut tmp_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut ele_max: ::core::ffi::c_double = 0.;
    let mut fp_DM_onsite: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 10]; 20] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 10]; 20];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_DM_onsite: [::core::ffi::c_char; 500] = [0; 500];
    let mut a: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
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
    Ns = CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] + 2 as ::core::ffi::c_int;
    a = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12189: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_13700: {
                let fresh1 = &raw mut *a.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Ns as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Ns as size_t)
            .wrapping_mul(Ns as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    if myid == Host_ID {
        'port_c_scope_13191: {
            sprintf(
                &raw mut file_DM_onsite as *mut ::core::ffi::c_char,
                b"%s%s.DM_onsite\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_DM_onsite = fopen(
                &raw mut file_DM_onsite as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_DM_onsite.is_null() {
                'port_c_scope_13195: {
                    setvbuf(
                        fp_DM_onsite,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"\n\n\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"       Occupation Number in LDA+U and Constraint DFT       \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"    Eigenvalues and eigenvectors for a matrix consisting   \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"           of occupation numbers on each site              \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    Name_Angular[0 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"s          \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"px         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"py         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"pz         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"d3z^2-r^2  \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"dx^2-y^2   \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"dxy        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"dxz        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"dyz        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"f5z^2-3r^2 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"f5xz^2-xr^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"f5yz^2-yr^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"fzx^2-zy^2 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"fxyz       \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [5 as ::core::ffi::c_int as usize] = b"fx^3-3*xy^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [6 as ::core::ffi::c_int as usize] = b"f3yx^2-y^3 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"g1         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"g2         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"g3         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"g4         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"g5         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [5 as ::core::ffi::c_int as usize] = b"g6         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [6 as ::core::ffi::c_int as usize] = b"g7         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [7 as ::core::ffi::c_int as usize] = b"g8         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [8 as ::core::ffi::c_int as usize] = b"g9         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[0 as ::core::ffi::c_int as usize] = b" 0\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[1 as ::core::ffi::c_int as usize] = b" 1\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[2 as ::core::ffi::c_int as usize] = b" 2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[3 as ::core::ffi::c_int as usize] = b" 3\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[4 as ::core::ffi::c_int as usize] = b" 4\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[5 as ::core::ffi::c_int as usize] = b" 5\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        }
    }
    'port_c_scope_12193: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_12261: {
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                if myid == ID {
                    'port_c_scope_12939: {
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_13001: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_13076: {
                                    'port_c_scope_13077: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_13081: {
                                                'port_c_scope_13082: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Total_NO
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_13086: {
                                                            *tmp_vec.offset(num as isize) =
                                                                *(*(*(*(*CGlobals::DM_onsite
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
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
                                spin += 1;
                            }
                        }
                        if myid != Host_ID {
                            'port_c_scope_13004: {
                                MPI_Isend(
                                    &raw mut num as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                                MPI_Wait(&raw mut request, &raw mut stat);
                                MPI_Isend(
                                    tmp_vec.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    num,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                } else if myid == Host_ID {
                    'port_c_scope_12942: {
                        MPI_Recv(
                            &raw mut num as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                        MPI_Recv(
                            tmp_vec.offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            num,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_12268: {
                        fprintf(
                            fp_DM_onsite,
                            b"\n %4d %4s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            Gc_AN,
                            *CGlobals::SpeName.offset(wan1 as isize),
                        );
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_12271: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_12275: {
                                    fprintf(
                                        fp_DM_onsite,
                                        b"\n     spin=%2d\n\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        spin,
                                    );
                                    ele_max = 0.0f64;
                                    'port_c_scope_12278: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_12799: {
                                                'port_c_scope_12800: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Total_NO
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_12804: {
                                                            *(*a.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                (j + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = *tmp_vec.offset(num as isize);
                                                            num += 1;
                                                            if ele_max
                                                                < fabs(
                                                                    *(*a.offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (j + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ),
                                                                )
                                                            {
                                                                ele_max = fabs(
                                                                    *(*a.offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (j + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ),
                                                                );
                                                            }
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    if 1.0e-13f64 < ele_max {
                                        'port_c_scope_12726: {
                                            'port_c_scope_12727: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_12731: {
                                                        'port_c_scope_12732: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_12736: {
                                                                    *(*a.offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (j + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) = *(*a.offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (j + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) / ele_max;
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
                                    Eigen_lapack(
                                        a,
                                        ko,
                                        *CGlobals::Spe_Total_NO.offset(wan1 as isize),
                                        *CGlobals::Spe_Total_NO.offset(wan1 as isize),
                                    );
                                    if 1.0e-13f64 < ele_max {
                                        'port_c_scope_12656: {
                                            'port_c_scope_12657: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wan1 as isize)
                                                {
                                                    'port_c_scope_12661: {
                                                        *ko.offset(
                                                            (i + 1 as ::core::ffi::c_int) as isize,
                                                        ) = *ko.offset(
                                                            (i + 1 as ::core::ffi::c_int) as isize,
                                                        ) * ele_max;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    }
                                    sum = 0.0f64;
                                    'port_c_scope_12283: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_12628: {
                                                sum += *ko
                                                    .offset((i + 1 as ::core::ffi::c_int) as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    fprintf(
                                        fp_DM_onsite,
                                        b"  Sum = %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        sum,
                                    );
                                    base = 8 as ::core::ffi::c_int;
                                    'port_c_scope_12286: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k
                                            < (*CGlobals::Spe_Total_NO.offset(wan1 as isize)
                                                - 1 as ::core::ffi::c_int)
                                                / base
                                                + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12290: {
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"                 \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                'port_c_scope_12293: {
                                                    i = k * base;
                                                    while i < k * base + base {
                                                        'port_c_scope_12533: {
                                                            if i < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_12536: {
                                                                    fprintf(
                                                                        fp_DM_onsite,
                                                                        b" %3d    \0" as *const u8 as *const ::core::ffi::c_char,
                                                                        i + 1 as ::core::ffi::c_int,
                                                                    );
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"  Individual     \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                'port_c_scope_12296: {
                                                    i = k * base;
                                                    while i < k * base + base {
                                                        'port_c_scope_12468: {
                                                            if i < *CGlobals::Spe_Total_NO
                                                                .offset(wan1 as isize)
                                                            {
                                                                'port_c_scope_12471: {
                                                                    fprintf(
                                                                        fp_DM_onsite,
                                                                        b"%7.4f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                        *ko.offset((i + 1 as ::core::ffi::c_int) as isize),
                                                                    );
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"\n\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                i = 0 as ::core::ffi::c_int;
                                                'port_c_scope_12299: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l <= Supported_MaxL {
                                                        'port_c_scope_12303: {
                                                            'port_c_scope_12304: {
                                                                mul = 0 as ::core::ffi::c_int;
                                                                while mul
                                                                    < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan1 as isize))
                                                                    .offset(l as isize)
                                                                {
                                                                    'port_c_scope_12308: {
                                                                        'port_c_scope_12309: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m
                                                                                < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                            {
                                                                                'port_c_scope_12313: {
                                                                                    fprintf(
                                                                                        fp_DM_onsite,
                                                                                        b"  %s%s  \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        Name_Angular[l as usize][m as usize],
                                                                                        Name_Multiple[mul as usize],
                                                                                    );
                                                                                    'port_c_scope_12315: {
                                                                                        j = k * base;
                                                                                        while j < k * base + base {
                                                                                            'port_c_scope_12330: {
                                                                                                if j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                                                                                    'port_c_scope_12333: {
                                                                                                        fprintf(
                                                                                                            fp_DM_onsite,
                                                                                                            b"%7.4f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                            *(*a.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                                                .offset((j + 1 as ::core::ffi::c_int) as isize),
                                                                                                        );
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            j += 1;
                                                                                        }
                                                                                    }
                                                                                    fprintf(
                                                                                        fp_DM_onsite,
                                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                    i += 1;
                                                                                }
                                                                                m += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    mul += 1;
                                                                }
                                                            }
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_12246: {
            fclose(fp_DM_onsite);
        }
    }
    'port_c_scope_12195: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_12223: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(tmp_vec as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Output_NonCollinear_OcpN() {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut mul1: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut to1: ::core::ffi::c_int = 0;
    let mut Ns: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut tmp_vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut fp_DM_onsite: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_DM_onsite: [::core::ffi::c_char; 500] = [0; 500];
    let mut a: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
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
    Ns = 2 as ::core::ffi::c_int * CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
        + 2 as ::core::ffi::c_int;
    a = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(Ns as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_10060: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_12098: {
                let fresh0 = &raw mut *a.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(Ns as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Ns as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(Ns as size_t)
            .wrapping_mul(Ns as size_t)
            .wrapping_mul(8 as size_t),
    ) as *mut ::core::ffi::c_double;
    if myid == Host_ID {
        'port_c_scope_11581: {
            sprintf(
                &raw mut file_DM_onsite as *mut ::core::ffi::c_char,
                b"%s%s.DM_onsite\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_DM_onsite = fopen(
                &raw mut file_DM_onsite as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_DM_onsite.is_null() {
                'port_c_scope_11585: {
                    setvbuf(
                        fp_DM_onsite,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"\n\n\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"       Occupation Number in LDA+U and Constraint DFT       \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"    Eigenvalues and eigenvectors for a matrix consisting   \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"           of occupation numbers on each site              \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_DM_onsite,
                        b"***********************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    Name_Angular[0 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"s          \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"px         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"py         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"pz         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"d3z^2-r^2  \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"dx^2-y^2   \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"dxy        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"dxz        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[2 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"dyz        \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"f5z^2-3r^2 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"f5xz^2-xr^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"f5yz^2-yr^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"fzx^2-zy^2 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"fxyz       \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [5 as ::core::ffi::c_int as usize] = b"fx^3-3*xy^2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[3 as ::core::ffi::c_int as usize]
                        [6 as ::core::ffi::c_int as usize] = b"f3yx^2-y^3 \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [0 as ::core::ffi::c_int as usize] = b"g1         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize] = b"g2         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize] = b"g3         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize] = b"g4         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [4 as ::core::ffi::c_int as usize] = b"g5         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [5 as ::core::ffi::c_int as usize] = b"g6         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [6 as ::core::ffi::c_int as usize] = b"g7         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [7 as ::core::ffi::c_int as usize] = b"g8         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Angular[4 as ::core::ffi::c_int as usize]
                        [8 as ::core::ffi::c_int as usize] = b"g9         \0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[0 as ::core::ffi::c_int as usize] = b" 0\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[1 as ::core::ffi::c_int as usize] = b" 1\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[2 as ::core::ffi::c_int as usize] = b" 2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[3 as ::core::ffi::c_int as usize] = b" 3\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[4 as ::core::ffi::c_int as usize] = b" 4\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    Name_Multiple[5 as ::core::ffi::c_int as usize] = b" 5\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                }
            }
        }
    }
    'port_c_scope_10064: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_10135: {
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                if myid == ID {
                    'port_c_scope_11092: {
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_11159: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_11236: {
                                    'port_c_scope_11237: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_11241: {
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .r;
                                                num += 1;
                                                *tmp_vec.offset(num as isize) =
                                                    (*(*(*(*(*(*CGlobals::NC_OcpN.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .i;
                                                num += 1;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if myid != Host_ID {
                            'port_c_scope_11162: {
                                MPI_Isend(
                                    &raw mut num as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                                MPI_Wait(&raw mut request, &raw mut stat);
                                MPI_Isend(
                                    tmp_vec.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    num,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                                MPI_Wait(&raw mut request, &raw mut stat);
                            }
                        }
                    }
                } else if myid == Host_ID {
                    'port_c_scope_11095: {
                        MPI_Recv(
                            &raw mut num as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                        MPI_Recv(
                            tmp_vec.offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            num,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_10142: {
                        fprintf(
                            fp_DM_onsite,
                            b"\n%4d %4s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            Gc_AN,
                            *CGlobals::SpeName.offset(wan1 as isize),
                        );
                        k = *CGlobals::Spe_Total_NO.offset(wan1 as isize);
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_10146: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                'port_c_scope_10763: {
                                    'port_c_scope_10764: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Spe_Total_NO.offset(wan1 as isize) {
                                            'port_c_scope_10768: {
                                                (*(*a.offset(
                                                    (i + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .r =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .i =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (j + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .r =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (j + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .i =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (j + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .r =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(
                                                    (j + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .i =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .r =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                                (*(*a.offset(
                                                    (i + k + 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset((j + 1 as ::core::ffi::c_int) as isize))
                                                .i =
                                                    *tmp_vec.offset(num as isize) + rnd(1.0e-14f64);
                                                num += 1;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        EigenBand_lapack(
                            a,
                            ko,
                            2 as ::core::ffi::c_int * k,
                            2 as ::core::ffi::c_int * k,
                            1 as ::core::ffi::c_int,
                        );
                        sum = 0.0f64;
                        'port_c_scope_10149: {
                            i = 0 as ::core::ffi::c_int;
                            while i < 2 as ::core::ffi::c_int * k {
                                'port_c_scope_10710: {
                                    sum += *ko.offset((i + 1 as ::core::ffi::c_int) as isize);
                                }
                                i += 1;
                            }
                        }
                        fprintf(
                            fp_DM_onsite,
                            b"    Sum of occupancy numbers = %15.12f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            sum,
                        );
                        num0 = 2 as ::core::ffi::c_int;
                        num1 = 2 as ::core::ffi::c_int * k / num0
                            + 1 as ::core::ffi::c_int
                                * (2 as ::core::ffi::c_int * k % num0 != 0 as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                        'port_c_scope_10153: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= num1 {
                                'port_c_scope_10157: {
                                    fprintf(
                                        fp_DM_onsite,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    'port_c_scope_10159: {
                                        i1 = -(2 as ::core::ffi::c_int);
                                        while i1 <= 0 as ::core::ffi::c_int {
                                            'port_c_scope_10468: {
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"                     \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                'port_c_scope_10470: {
                                                    j = 1 as ::core::ffi::c_int;
                                                    while j <= num0 {
                                                        'port_c_scope_10509: {
                                                            j1 = num0
                                                                * (i - 1 as ::core::ffi::c_int)
                                                                + j;
                                                            if j1 <= 2 as ::core::ffi::c_int * k {
                                                                'port_c_scope_10513: {
                                                                    if i1
                                                                        == -(2
                                                                            as ::core::ffi::c_int)
                                                                    {
                                                                        'port_c_scope_10516: {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b" %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                j1,
                                                                            );
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"                                   \0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                    } else if i1
                                                                        == -(1
                                                                            as ::core::ffi::c_int)
                                                                    {
                                                                        'port_c_scope_10519: {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"   %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                *ko.offset(j1 as isize),
                                                                            );
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"                             \0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                    } else if i1
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10522: {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"     Re(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"     Im(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"     Re(D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"     Im(D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_DM_onsite,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                                if i1 == -(1 as ::core::ffi::c_int) {
                                                    fprintf(
                                                        fp_DM_onsite,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                                if i1 == 0 as ::core::ffi::c_int {
                                                    fprintf(
                                                        fp_DM_onsite,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    'port_c_scope_10160: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l <= Supported_MaxL {
                                            'port_c_scope_10164: {
                                                'port_c_scope_10165: {
                                                    mul = 0 as ::core::ffi::c_int;
                                                    while mul
                                                        < *(*CGlobals::Spe_Num_Basis
                                                            .offset(wan1 as isize))
                                                        .offset(l as isize)
                                                    {
                                                        'port_c_scope_10169: {
                                                            'port_c_scope_10170: {
                                                                m = 0 as ::core::ffi::c_int;
                                                                while m < 2 as ::core::ffi::c_int
                                                                    * l
                                                                    + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_10174: {
                                                                        if l == 0 as ::core::ffi::c_int
                                                                            && mul == 0 as ::core::ffi::c_int
                                                                            && m == 0 as ::core::ffi::c_int
                                                                        {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"%4d %3s %s %s\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                Gc_AN,
                                                                                *CGlobals::SpeName.offset(wan1 as isize),
                                                                                Name_Multiple[mul as usize],
                                                                                Name_Angular[l as usize][m as usize],
                                                                            );
                                                                        } else {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"         %s %s\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                Name_Multiple[mul as usize],
                                                                                Name_Angular[l as usize][m as usize],
                                                                            );
                                                                        }
                                                                        'port_c_scope_10176: {
                                                                            j = 1 as ::core::ffi::c_int;
                                                                            while j <= num0 {
                                                                                'port_c_scope_10221: {
                                                                                    j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                    if (0 as ::core::ffi::c_int) < i1
                                                                                        && j1 <= 2 as ::core::ffi::c_int * k
                                                                                    {
                                                                                        'port_c_scope_10225: {
                                                                                            fprintf(
                                                                                                fp_DM_onsite,
                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                (*(*a.offset(i1 as isize)).offset(j1 as isize)).r,
                                                                                            );
                                                                                            fprintf(
                                                                                                fp_DM_onsite,
                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                (*(*a.offset(i1 as isize)).offset(j1 as isize)).i,
                                                                                            );
                                                                                            fprintf(
                                                                                                fp_DM_onsite,
                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                (*(*a.offset((i1 + k) as isize)).offset(j1 as isize)).r,
                                                                                            );
                                                                                            fprintf(
                                                                                                fp_DM_onsite,
                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                (*(*a.offset((i1 + k) as isize)).offset(j1 as isize)).i,
                                                                                            );
                                                                                        }
                                                                                    }
                                                                                }
                                                                                j += 1;
                                                                            }
                                                                        }
                                                                        fprintf(
                                                                            fp_DM_onsite,
                                                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                        if i1 == -(1
                                                                            as ::core::ffi::c_int)
                                                                        {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                        if i1 == 0
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            fprintf(
                                                                                fp_DM_onsite,
                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                        i1 += 1;
                                                                    }
                                                                    m += 1;
                                                                }
                                                            }
                                                        }
                                                        mul += 1;
                                                    }
                                                }
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_10118: {
            fclose(fp_DM_onsite);
        }
    }
    'port_c_scope_10066: {
        i = 0 as ::core::ffi::c_int;
        while i < Ns {
            'port_c_scope_10095: {
                free(*a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(a as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(tmp_vec as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_dTN(
    mut constraint_flag: ::core::ffi::c_int,
    mut TN: *mut [dcomplex; 2],
    mut dTN: *mut [[[dcomplex; 2]; 2]; 2],
    mut U: *mut [dcomplex; 2],
    mut theta: *mut ::core::ffi::c_double,
    mut phi: *mut ::core::ffi::c_double,
) {
    let mut dphi0: ::core::ffi::c_double = 0.;
    let mut dtheta0: ::core::ffi::c_double = 0.;
    let mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Nup: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ndn: dcomplex = dcomplex { r: 0., i: 0. };
    let mut I0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut I1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cphi: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctheta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cot: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sit: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cop: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sip: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp5: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp6: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp7: dcomplex = dcomplex { r: 0., i: 0. };
    let mut coe0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct5: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct6: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct7: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct8: dcomplex = dcomplex { r: 0., i: 0. };
    I0 = Complex(0.0f64, 1.0f64);
    I1 = Complex(0.0f64, -1.0f64);
    d11 = (*TN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize];
    d12 = (*TN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    d21 = (*TN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize];
    d22 = (*TN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    cphi = Complex(
        *phi.offset(0 as ::core::ffi::c_int as isize),
        *phi.offset(1 as ::core::ffi::c_int as isize),
    );
    ctheta = Complex(
        *theta.offset(0 as ::core::ffi::c_int as isize),
        *theta.offset(1 as ::core::ffi::c_int as isize),
    );
    cot = Ccos(ctheta);
    sit = Csin(ctheta);
    cop = Ccos(cphi);
    sip = Csin(cphi);
    dphi11 = Complex(0.0f64, 0.0f64);
    dphi22 = Complex(0.0f64, 0.0f64);
    ctmp1 = Complex(0.0f64, 0.5f64);
    ctmp2 = Complex(0.0f64, -0.5f64);
    ctmp3 = Cmul(d12, d21);
    ct1 = Cdiv(d21, ctmp3);
    ct2 = Cdiv(d12, ctmp3);
    dphi12 = Cmul(ctmp1, ct1);
    dphi21 = Cmul(ctmp2, ct2);
    ct1 = Csub(d11, d22);
    ct2 = Csub(d11, d22);
    ctmp1 = Cmul(ct1, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp2 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp2, ctmp2);
    ct2 = Cadd(ctmp1, ct1);
    ctmp3 = Cdiv(ctmp1, ct2);
    ct1 = Cmul(ctmp3, ctmp2);
    ct2 = Cdiv(ct1, ctmp1);
    dtheta11 = RCmul(-1.0f64, ct1);
    ct1 = Cmul(ctmp3, ctmp2);
    dtheta22 = Cdiv(ct1, ctmp1);
    ct1 = Cmul(I0, cphi);
    ctmp4 = Cexp(ct1);
    ct1 = Cmul(I0, d12);
    ct2 = Cmul(ct1, dphi12);
    ct3 = Cmul(I0, cphi);
    ct4 = Cexp(ct3);
    ctmp5 = Cmul(ct2, ct3);
    ct1 = Cmul(I0, d21);
    ct2 = Cmul(ct1, dphi12);
    ct3 = Cmul(I1, cphi);
    ct4 = Cexp(ct3);
    ctmp6 = Cmul(ct2, ct4);
    ct1 = Csub(d11, d22);
    ctmp7 = Cdiv(ctmp3, ct1);
    ct1 = Cadd(ctmp4, ctmp5);
    ct2 = Csub(ct1, ctmp6);
    dtheta12 = Cmul(ctmp7, ct2);
    ct1 = Cmul(I1, cphi);
    ctmp4 = Cexp(ct1);
    ct1 = Cmul(I0, d12);
    ct2 = Cmul(ct1, dphi21);
    ct3 = Cmul(I0, cphi);
    ct4 = Cexp(ct3);
    ctmp5 = Cmul(ct2, ct4);
    ct1 = Cmul(I0, d21);
    ct2 = Cmul(ct1, dphi21);
    ct3 = Cmul(I1, cphi);
    ct4 = Cexp(ct3);
    ctmp6 = Cmul(ct2, ct4);
    ct1 = Csub(d11, d22);
    ctmp7 = Cdiv(ctmp3, ct1);
    ct1 = Cadd(ctmp4, ctmp5);
    ct2 = Csub(ct1, ctmp6);
    dtheta21 = Cmul(ctmp7, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Cadd(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta11);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta11);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    dNup11 = RCmul(0.5f64, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Csub(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta22);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta22);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    dNup22 = RCmul(0.5f64, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta12);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    ct3 = Cadd(ct2, ctmp6);
    dNup12 = RCmul(0.5f64, ct3);
    ct1 = Cmul(I1, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d21, ct2);
    ct4 = Cmul(I0, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d12, ct5);
    ctmp5 = Cadd(ct5, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta21);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    ct3 = Cadd(ct2, ctmp6);
    dNup21 = RCmul(0.5f64, ct3);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Csub(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta11);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta11);
    ct1 = Cadd(ctmp1, ctmp2);
    ct2 = Csub(ct1, ctmp4);
    dNdn11 = RCmul(0.5f64, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Cadd(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta22);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta22);
    ct1 = Cadd(ctmp1, ctmp2);
    ct2 = Csub(ct1, ctmp4);
    dNdn22 = RCmul(0.5f64, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta12);
    ct1 = Csub(ctmp2, ctmp1);
    ct2 = Csub(ct1, ctmp4);
    ct3 = Csub(ct2, ctmp6);
    dNdn12 = RCmul(0.5f64, ct3);
    ct1 = Cmul(I1, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta21);
    ct1 = Csub(ctmp2, ctmp1);
    ct2 = Csub(ct1, ctmp4);
    ct3 = Csub(ct2, ctmp6);
    dNdn21 = RCmul(0.5f64, ct3);
    if constraint_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_21070: {
            Nup = dNup11;
            Ndn = dNdn11;
        }
    } else if constraint_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_21073: {
            Nup.r = 0.5f64 * (dNup11.r + dNdn11.r);
            Nup.i = 0.5f64 * (dNup11.i + dNdn11.i);
            Ndn.r = 0.5f64 * (dNup11.r + dNdn11.r);
            Ndn.i = 0.5f64 * (dNup11.i + dNdn11.i);
        }
    }
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = 0.0f64;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.r
        * (-(*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * (-(*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.r
        * (-(*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * (-(*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = 0.0f64;
    if constraint_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_20331: {
            Nup = dNup22;
            Ndn = dNdn22;
        }
    } else if constraint_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_20334: {
            Nup.r = 0.5f64 * (dNup22.r + dNdn22.r);
            Nup.i = 0.5f64 * (dNup22.i + dNdn22.i);
            Ndn.r = 0.5f64 * (dNup22.r + dNdn22.r);
            Ndn.i = 0.5f64 * (dNup22.i + dNdn22.i);
        }
    }
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = 0.0f64;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.r
        * (-(*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * (-(*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.r
        * (-(*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * (-(*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = 0.0f64;
    if constraint_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_19592: {
            Nup = dNup12;
            Ndn = dNdn12;
        }
    } else if constraint_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_19595: {
            Nup.r = 0.5f64 * (dNup12.r + dNdn12.r);
            Nup.i = 0.5f64 * (dNup12.i + dNdn12.i);
            Ndn.r = 0.5f64 * (dNup12.r + dNdn12.r);
            Ndn.i = 0.5f64 * (dNup12.i + dNdn12.i);
        }
    }
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.i
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.i
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    tmp1.r = (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp1.i = -(*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
        * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp2.r = (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp2.i = -(*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
        * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r * tmp1.r - Nup.i * tmp1.i + Ndn.r * tmp2.r - Ndn.i * tmp2.i;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.r * tmp1.i + Nup.i * tmp1.r + Ndn.r * tmp2.i + Ndn.i * tmp2.r;
    tmp1.r = (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp1.i = -(*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
        * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp2.r = (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp2.i = -(*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
        * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r * tmp1.r - Nup.i * tmp1.i + Ndn.r * tmp2.r - Ndn.i * tmp2.i;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.r * tmp1.i + Nup.i * tmp1.r + Ndn.r * tmp2.i + Ndn.i * tmp2.r;
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.i
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.i
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    if constraint_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_18573: {
            Nup = dNup21;
            Ndn = dNdn21;
        }
    } else if constraint_flag == 2 as ::core::ffi::c_int {
        'port_c_scope_18576: {
            Nup.r = 0.5f64 * (dNup21.r + dNdn21.r);
            Nup.i = 0.5f64 * (dNup21.i + dNdn21.i);
            Ndn.r = 0.5f64 * (dNup21.r + dNdn21.r);
            Ndn.i = 0.5f64 * (dNup21.i + dNdn21.i);
        }
    }
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.i
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.i
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [0 as ::core::ffi::c_int as usize]
                        .i);
    tmp1.r = (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp1.i = -(*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
        * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp2.r = (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
            * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    tmp2.i = -(*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i
        * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
            * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r * tmp1.r - Nup.i * tmp1.i + Ndn.r * tmp2.r - Ndn.i * tmp2.i;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.r * tmp1.i + Nup.i * tmp1.r + Ndn.r * tmp2.i + Ndn.i * tmp2.r;
    tmp1.r = (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp1.i = -(*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
        * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp2.r = (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
        * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
            * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    tmp2.i = -(*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
        * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].r
        + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize].i;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .r = Nup.r * tmp1.r - Nup.i * tmp1.i + Ndn.r * tmp2.r - Ndn.i * tmp2.i;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        .i = Nup.r * tmp1.i + Nup.i * tmp1.r + Ndn.r * tmp2.i + Ndn.i * tmp2.r;
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .r = Nup.r
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.r
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
    (*dTN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        .i = Nup.i
        * ((*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
            + (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].i
                * (*U.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i)
        + Ndn.i
            * ((*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize].r
                * (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .r
                + (*U.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize]
                    .i
                    * (*U.offset(1 as ::core::ffi::c_int as isize))
                        [1 as ::core::ffi::c_int as usize]
                        .i);
}
pub unsafe extern "C" fn Calc_dSxyz(
    mut TN: *mut [dcomplex; 2],
    mut dSx: *mut [dcomplex; 2],
    mut dSy: *mut [dcomplex; 2],
    mut dSz: *mut [dcomplex; 2],
    mut Nup: *mut ::core::ffi::c_double,
    mut Ndn: *mut ::core::ffi::c_double,
    mut theta: *mut ::core::ffi::c_double,
    mut phi: *mut ::core::ffi::c_double,
) {
    let mut dphi0: ::core::ffi::c_double = 0.;
    let mut dtheta0: ::core::ffi::c_double = 0.;
    let mut tmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut tmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut I0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut I1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut d22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dphi22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cphi: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctheta: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cot: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sit: dcomplex = dcomplex { r: 0., i: 0. };
    let mut cop: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sip: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtheta22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNup22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn11: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn12: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn21: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dNdn22: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dS_dNup: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dS_dNdn: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dS_dt: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dS_dp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp5: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp6: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ctmp7: dcomplex = dcomplex { r: 0., i: 0. };
    let mut coe0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct3: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct4: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct5: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct6: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct7: dcomplex = dcomplex { r: 0., i: 0. };
    let mut ct8: dcomplex = dcomplex { r: 0., i: 0. };
    I0 = Complex(0.0f64, 1.0f64);
    I1 = Complex(0.0f64, -1.0f64);
    d11 = (*TN.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize];
    d12 = (*TN.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    d21 = (*TN.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize];
    d22 = (*TN.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize];
    cphi = Complex(
        *phi.offset(0 as ::core::ffi::c_int as isize),
        *phi.offset(1 as ::core::ffi::c_int as isize),
    );
    ctheta = Complex(
        *theta.offset(0 as ::core::ffi::c_int as isize),
        *theta.offset(1 as ::core::ffi::c_int as isize),
    );
    cot = Ccos(ctheta);
    sit = Csin(ctheta);
    cop = Ccos(cphi);
    sip = Csin(cphi);
    dphi11 = Complex(0.0f64, 0.0f64);
    dphi22 = Complex(0.0f64, 0.0f64);
    ctmp1 = Complex(0.0f64, 0.5f64);
    ctmp2 = Complex(0.0f64, -0.5f64);
    ctmp3 = Cmul(d12, d21);
    ct1 = Cdiv(d21, ctmp3);
    ct2 = Cdiv(d12, ctmp3);
    dphi12 = Cmul(ctmp1, ct1);
    dphi21 = Cmul(ctmp2, ct2);
    ct1 = Csub(d11, d22);
    ct2 = Csub(d11, d22);
    ctmp1 = Cmul(ct1, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp2 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp2, ctmp2);
    ct2 = Cadd(ctmp1, ct1);
    ctmp3 = Cdiv(ctmp1, ct2);
    ct1 = Cmul(ctmp3, ctmp2);
    ct2 = Cdiv(ct1, ctmp1);
    dtheta11 = RCmul(-1.0f64, ct1);
    ct1 = Cmul(ctmp3, ctmp2);
    dtheta22 = Cdiv(ct1, ctmp1);
    ct1 = Cmul(I0, cphi);
    ctmp4 = Cexp(ct1);
    ct1 = Cmul(I0, d12);
    ct2 = Cmul(ct1, dphi12);
    ct3 = Cmul(I0, cphi);
    ct4 = Cexp(ct3);
    ctmp5 = Cmul(ct2, ct3);
    ct1 = Cmul(I0, d21);
    ct2 = Cmul(ct1, dphi12);
    ct3 = Cmul(I1, cphi);
    ct4 = Cexp(ct3);
    ctmp6 = Cmul(ct2, ct4);
    ct1 = Csub(d11, d22);
    ctmp7 = Cdiv(ctmp3, ct1);
    ct1 = Cadd(ctmp4, ctmp5);
    ct2 = Csub(ct1, ctmp6);
    dtheta12 = Cmul(ctmp7, ct2);
    ct1 = Cmul(I1, cphi);
    ctmp4 = Cexp(ct1);
    ct1 = Cmul(I0, d12);
    ct2 = Cmul(ct1, dphi21);
    ct3 = Cmul(I0, cphi);
    ct4 = Cexp(ct3);
    ctmp5 = Cmul(ct2, ct4);
    ct1 = Cmul(I0, d21);
    ct2 = Cmul(ct1, dphi21);
    ct3 = Cmul(I1, cphi);
    ct4 = Cexp(ct3);
    ctmp6 = Cmul(ct2, ct4);
    ct1 = Csub(d11, d22);
    ctmp7 = Cdiv(ctmp3, ct1);
    ct1 = Cadd(ctmp4, ctmp5);
    ct2 = Csub(ct1, ctmp6);
    dtheta21 = Cmul(ctmp7, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Cadd(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta11);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta11);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    dNup11 = RCmul(0.5f64, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Csub(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta22);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta22);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    dNup22 = RCmul(0.5f64, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta12);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    ct3 = Cadd(ct2, ctmp6);
    dNup12 = RCmul(0.5f64, ct3);
    ct1 = Cmul(I1, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d21, ct2);
    ct4 = Cmul(I0, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d12, ct5);
    ctmp5 = Cadd(ct5, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta21);
    ct1 = Csub(ctmp1, ctmp2);
    ct2 = Cadd(ct1, ctmp4);
    ct3 = Cadd(ct2, ctmp6);
    dNup21 = RCmul(0.5f64, ct3);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Csub(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta11);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta11);
    ct1 = Cadd(ctmp1, ctmp2);
    ct2 = Csub(ct1, ctmp4);
    dNdn11 = RCmul(0.5f64, ct2);
    ct1 = Complex(1.0f64, 0.0f64);
    ctmp1 = Cadd(ct1, cot);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta22);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp3 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp3, cot);
    ctmp4 = Cmul(ct1, dtheta22);
    ct1 = Cadd(ctmp1, ctmp2);
    ct2 = Csub(ct1, ctmp4);
    dNdn22 = RCmul(0.5f64, ct2);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi12);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta12);
    ct1 = Csub(ctmp2, ctmp1);
    ct2 = Csub(ct1, ctmp4);
    ct3 = Csub(ct2, ctmp6);
    dNdn12 = RCmul(0.5f64, ct3);
    ct1 = Cmul(I1, cphi);
    ct2 = Cexp(ct1);
    ctmp1 = Cmul(ct2, sit);
    ct1 = Csub(d11, d22);
    ct2 = Cmul(ct1, sit);
    ctmp2 = Cmul(ct2, dtheta21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ct7 = Csub(ct3, ct6);
    ctmp3 = Cmul(I0, ct7);
    ct1 = Cmul(ctmp3, sit);
    ctmp4 = Cmul(ct1, dphi21);
    ct1 = Cmul(I0, cphi);
    ct2 = Cexp(ct1);
    ct3 = Cmul(d12, ct2);
    ct4 = Cmul(I1, cphi);
    ct5 = Cexp(ct4);
    ct6 = Cmul(d21, ct5);
    ctmp5 = Cadd(ct3, ct6);
    ct1 = Cmul(ctmp5, cot);
    ctmp6 = Cmul(ct1, dtheta21);
    ct1 = Csub(ctmp2, ctmp1);
    ct2 = Csub(ct1, ctmp4);
    ct3 = Csub(ct2, ctmp6);
    dNdn21 = RCmul(0.5f64, ct3);
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Cmul(ct1, sit);
    dS_dNup = Cmul(ct2, cop);
    ct1 = Complex(-0.5f64, 0.0f64);
    ct2 = Cmul(ct1, sit);
    dS_dNdn = Cmul(ct2, cop);
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Complex(*Nup.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct3 = Complex(*Ndn.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct4 = Csub(ct2, ct3);
    ct5 = Cmul(ct1, ct4);
    ct6 = Cmul(ct5, cot);
    ct7 = Cmul(ct6, cop);
    dS_dt = ct7;
    ct1 = Complex(-0.5f64, 0.0f64);
    ct2 = Complex(*Nup.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct3 = Complex(*Ndn.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct4 = Csub(ct2, ct3);
    ct5 = Cmul(ct1, ct4);
    ct6 = Cmul(ct5, sit);
    ct7 = Cmul(ct6, sip);
    dS_dp = ct7;
    ct1 = Cmul(dS_dNup, dNup11);
    ct2 = Cmul(dS_dNdn, dNdn11);
    ct3 = Cmul(dS_dt, dtheta11);
    ct4 = Cmul(dS_dp, dphi11);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSx.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup12);
    ct2 = Cmul(dS_dNdn, dNdn12);
    ct3 = Cmul(dS_dt, dtheta12);
    ct4 = Cmul(dS_dp, dphi12);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSx.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup21);
    ct2 = Cmul(dS_dNdn, dNdn21);
    ct3 = Cmul(dS_dt, dtheta21);
    ct4 = Cmul(dS_dp, dphi21);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSx.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup22);
    ct2 = Cmul(dS_dNdn, dNdn22);
    ct3 = Cmul(dS_dt, dtheta22);
    ct4 = Cmul(dS_dp, dphi22);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSx.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Cmul(ct1, sit);
    dS_dNup = Cmul(ct2, sip);
    ct1 = Complex(-0.5f64, 0.0f64);
    ct2 = Cmul(ct1, sit);
    dS_dNdn = Cmul(ct2, sip);
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Complex(*Nup.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct3 = Complex(*Ndn.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct4 = Csub(ct2, ct3);
    ct5 = Cmul(ct1, ct4);
    ct6 = Cmul(ct5, cot);
    ct7 = Cmul(ct6, sip);
    dS_dt = ct7;
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Complex(*Nup.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct3 = Complex(*Ndn.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct4 = Csub(ct2, ct3);
    ct5 = Cmul(ct1, ct4);
    ct6 = Cmul(ct5, sit);
    ct7 = Cmul(ct6, cop);
    dS_dp = ct7;
    ct1 = Cmul(dS_dNup, dNup11);
    ct2 = Cmul(dS_dNdn, dNdn11);
    ct3 = Cmul(dS_dt, dtheta11);
    ct4 = Cmul(dS_dp, dphi11);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSy.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup12);
    ct2 = Cmul(dS_dNdn, dNdn12);
    ct3 = Cmul(dS_dt, dtheta12);
    ct4 = Cmul(dS_dp, dphi12);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSy.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup21);
    ct2 = Cmul(dS_dNdn, dNdn21);
    ct3 = Cmul(dS_dt, dtheta21);
    ct4 = Cmul(dS_dp, dphi21);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSy.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup22);
    ct2 = Cmul(dS_dNdn, dNdn22);
    ct3 = Cmul(dS_dt, dtheta22);
    ct4 = Cmul(dS_dp, dphi22);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSy.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Complex(0.5f64, 0.0f64);
    ct2 = Cmul(ct1, cot);
    dS_dNup = ct2;
    ct1 = Complex(-0.5f64, 0.0f64);
    ct2 = Cmul(ct1, cot);
    dS_dNdn = ct2;
    ct1 = Complex(-0.5f64, 0.0f64);
    ct2 = Complex(*Nup.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct3 = Complex(*Ndn.offset(0 as ::core::ffi::c_int as isize), 0.0f64);
    ct4 = Csub(ct2, ct3);
    ct5 = Cmul(ct1, ct4);
    ct6 = Cmul(ct5, sit);
    dS_dt = ct6;
    ct1 = Complex(0.0f64, 0.0f64);
    dS_dp = ct1;
    ct1 = Cmul(dS_dNup, dNup11);
    ct2 = Cmul(dS_dNdn, dNdn11);
    ct3 = Cmul(dS_dt, dtheta11);
    ct4 = Cmul(dS_dp, dphi11);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSz.offset(0 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup12);
    ct2 = Cmul(dS_dNdn, dNdn12);
    ct3 = Cmul(dS_dt, dtheta12);
    ct4 = Cmul(dS_dp, dphi12);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSz.offset(0 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup21);
    ct2 = Cmul(dS_dNdn, dNdn21);
    ct3 = Cmul(dS_dt, dtheta21);
    ct4 = Cmul(dS_dp, dphi21);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSz.offset(1 as ::core::ffi::c_int as isize))[0 as ::core::ffi::c_int as usize] = ct7;
    ct1 = Cmul(dS_dNup, dNup22);
    ct2 = Cmul(dS_dNdn, dNdn22);
    ct3 = Cmul(dS_dt, dtheta22);
    ct4 = Cmul(dS_dp, dphi22);
    ct5 = Cadd(ct1, ct2);
    ct6 = Cadd(ct5, ct3);
    ct7 = Cadd(ct6, ct4);
    (*dSz.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] = ct7;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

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
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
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
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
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
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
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
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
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
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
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
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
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
        pub(super) static mut level_fileout: ::core::ffi::c_int;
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
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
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
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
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
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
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
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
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
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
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
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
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
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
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
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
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
pub struct ompi_op_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_request_t {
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

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_Occupation_Number_LDA_U_0_Occupation_Number_LDA_U(
        SCF_iter: ::core::ffi::c_int,
        SucceedReadingDMfile: ::core::ffi::c_int,
        dUele: ::core::ffi::c_double,
        ECE: *mut ::core::ffi::c_double,
        mode: *mut ::core::ffi::c_char,
    ) {
        super::Occupation_Number_LDA_U(SCF_iter, SucceedReadingDMfile, dUele, ECE, mode)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_Occupation_Number_LDA_U_0_Calc_dSxyz(
        TN: *mut [dcomplex; 2],
        dSx: *mut [dcomplex; 2],
        dSy: *mut [dcomplex; 2],
        dSz: *mut [dcomplex; 2],
        Nup: *mut ::core::ffi::c_double,
        Ndn: *mut ::core::ffi::c_double,
        theta: *mut ::core::ffi::c_double,
        phi: *mut ::core::ffi::c_double,
    ) {
        super::Calc_dSxyz(TN, dSx, dSy, dSz, Nup, Ndn, theta, phi)
    }
}
