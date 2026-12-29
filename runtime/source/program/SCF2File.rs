// Original source: source/SCF2File.c.
// /**********************************************************************
//   SCF2File.c:
//
//      SCF2File.c is a subroutine to output connectivity, Hamiltonian,
//      overlap, and etc. to a binary file, filename.scfout.
//
//   Log of SCF2DFT.c:
//
//      01/July/2003  Released by T.Ozaki
//      17/Sep./2019  Modified by N. Yamaguchi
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
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn Get_dOrbitals(
        wan: ::core::ffi::c_int,
        R: ::core::ffi::c_double,
        Q: ::core::ffi::c_double,
        P: ::core::ffi::c_double,
        dChi: *mut *mut ::core::ffi::c_double,
    );
    fn Get_Grid_XYZ(GN: ::core::ffi::c_int, xyz: *mut ::core::ffi::c_double);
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
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Bcast"]
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MAX_LINE_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const SCFOUT_VERSION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn SCF2File(
    mut mode: *mut ::core::ffi::c_char,
    mut inputfile: *mut ::core::ffi::c_char,
) {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut fname: [::core::ffi::c_char; 500] = [0; 500];
    let mut operate: [::core::ffi::c_char; 300] = [0; 300];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut succeed_open: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    let mut direction: ::core::ffi::c_int = 0;
    let mut order: ::core::ffi::c_int = 0;
    OLPpo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_13401: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_19486: {
                let fresh7 = &raw mut *OLPpo.offset(direction as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::order_max as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_19488: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_19492: {
                            let fresh8 = &raw mut *(*OLPpo.offset(direction as isize))
                                .offset(order as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                0 as ::core::ffi::c_int;
                            'port_c_scope_19495: {
                                Mc_AN = 0 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_19499: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_19665: {
                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_19666: {
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno0 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            }
                                        }
                                        let fresh9 = &raw mut *(*(*OLPpo
                                            .offset(direction as isize))
                                        .offset(order as isize))
                                        .offset(Mc_AN as isize);
                                        *fresh9 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_19502: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_19506: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_19582: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_19583: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    let fresh10 = &raw mut *(*(*(*OLPpo
                                                        .offset(direction as isize))
                                                    .offset(order as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    *fresh10 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno0 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_19509: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_19513: {
                                                                let fresh11 =
                                                                    &raw mut *(*(*(*(*OLPpo
                                                                        .offset(
                                                                            direction as isize,
                                                                        ))
                                                                    .offset(order as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize);
                                                                *fresh11 = malloc(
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
                        order += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    OLPmo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_13403: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_19233: {
                let fresh12 = &raw mut *OLPmo.offset(direction as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_19236: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_19240: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_19394: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_19395: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            let fresh13 = &raw mut *(*OLPmo.offset(direction as isize))
                                .offset(Mc_AN as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_19243: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_19247: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_19315: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_19316: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh14 = &raw mut *(*(*OLPmo
                                            .offset(direction as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh14 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_19250: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_19254: {
                                                    let fresh15 = &raw mut *(*(*(*OLPmo
                                                        .offset(direction as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh15 =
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
            direction += 1;
        }
    }
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_13918: {
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.scfout\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            if myid == Host_ID {
                'port_c_scope_19155: {
                    fp = fopen(
                        &raw mut fname as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp.is_null() {
                        'port_c_scope_19158: {
                            setvbuf(
                                fp,
                                &raw mut buf as *mut ::core::ffi::c_char,
                                _IOFBF,
                                fp_bsize as size_t,
                            );
                            succeed_open = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_19159: {
                            succeed_open = 0 as ::core::ffi::c_int;
                            printf(
                                b"Failure of making the scfout file (%s).\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut fname as *mut ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
            MPI_Bcast(
                &raw mut succeed_open as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            if succeed_open == 1 as ::core::ffi::c_int {
                'port_c_scope_13924: {
                    if myid == Host_ID {
                        printf(
                            b"Save the scfout file (%s)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut fname as *mut ::core::ffi::c_char,
                        );
                    }
                    Calc_OLPpo(OLPpo);
                    Calc_OLPmo(OLPmo);
                    Output(fp, inputfile, OLPpo, OLPmo);
                    if myid == Host_ID {
                        fclose(fp);
                    }
                }
            }
        }
    }
    'port_c_scope_13405: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_13664: {
                'port_c_scope_13665: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_13680: {
                            *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                0 as ::core::ffi::c_int;
                            'port_c_scope_13682: {
                                Mc_AN = 0 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_13702: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_13846: {
                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                tno0 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_13847: {
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno0 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            }
                                        }
                                        'port_c_scope_13704: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_13727: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_13793: {
                                                            tno1 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_13794: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno1 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                        }
                                                    }
                                                    'port_c_scope_13729: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tno0 {
                                                            'port_c_scope_13756: {
                                                                free(
                                                                    *(*(*(*(*OLPpo.offset(
                                                                        direction as isize,
                                                                    ))
                                                                    .offset(order as isize))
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
                                                        *(*(*(*OLPpo.offset(direction as isize))
                                                            .offset(order as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(
                                            *(*(*OLPpo.offset(direction as isize))
                                                .offset(order as isize))
                                            .offset(Mc_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    Mc_AN += 1;
                                }
                            }
                            free(*(*OLPpo.offset(direction as isize)).offset(order as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        order += 1;
                    }
                }
                free(*OLPpo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(OLPpo as *mut ::core::ffi::c_void);
    OLPpo = ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    'port_c_scope_13408: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_13428: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_13430: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_13446: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_13586: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_13587: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_13448: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_13468: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_13529: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_13530: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_13470: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_13494: {
                                                    free(
                                                        *(*(*(*OLPmo.offset(direction as isize))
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
                                            *(*(*OLPmo.offset(direction as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*OLPmo.offset(direction as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*OLPmo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(OLPmo as *mut ::core::ffi::c_void);
    OLPmo = ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
}
unsafe extern "C" fn Output(
    mut fp: *mut FILE,
    mut inputfile: *mut ::core::ffi::c_char,
    mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut can: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut Qwan: ::core::ffi::c_int = 0;
    let mut q_AN: ::core::ffi::c_int = 0;
    let mut Mq_AN: ::core::ffi::c_int = 0;
    let mut Gq_AN: ::core::ffi::c_int = 0;
    let mut Rnq: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut p_vec: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Tmp_Vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut d_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut fp_inp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut strg: [::core::ffi::c_char; 256] = [0; 256];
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
    if myid == Host_ID {
        'port_c_scope_16917: {
            i = 0 as ::core::ffi::c_int;
            i_vec[0 as ::core::ffi::c_int as usize] = CGlobals::atomnum;
            let mut version: ::core::ffi::c_int = SCFOUT_VERSION;
            i_vec[1 as ::core::ffi::c_int as usize] =
                CGlobals::SpinP_switch + 4 as ::core::ffi::c_int * version;
            i_vec[2 as ::core::ffi::c_int as usize] = CGlobals::Catomnum;
            i_vec[3 as ::core::ffi::c_int as usize] = CGlobals::Latomnum;
            i_vec[4 as ::core::ffi::c_int as usize] = CGlobals::Ratomnum;
            i_vec[5 as ::core::ffi::c_int as usize] = CGlobals::TCpyCell;
            fwrite(
                &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                6 as size_t,
                fp,
            );
            i_vec[0 as ::core::ffi::c_int as usize] = CGlobals::order_max;
            fwrite(
                &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            'port_c_scope_16929: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_17290: {
                        fwrite(
                            *CGlobals::atv.offset(Rn as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                    }
                    Rn += 1;
                }
            }
            'port_c_scope_16930: {
                Rn = 0 as ::core::ffi::c_int;
                while Rn <= CGlobals::TCpyCell {
                    'port_c_scope_17261: {
                        fwrite(
                            *CGlobals::atv_ijk.offset(Rn as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            4 as size_t,
                            fp,
                        );
                    }
                    Rn += 1;
                }
            }
            p_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::atomnum as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_16932: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_17209: {
                        wan1 = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                        TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                        *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) = TNO1;
                    }
                    ct_AN += 1;
                }
            }
            fwrite(
                p_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                CGlobals::atomnum as size_t,
                fp,
            );
            free(p_vec as *mut ::core::ffi::c_void);
            p_vec = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::atomnum as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_16936: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_17153: {
                        *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) =
                            *CGlobals::FNAN.offset(ct_AN as isize);
                    }
                    ct_AN += 1;
                }
            }
            fwrite(
                p_vec as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                CGlobals::atomnum as size_t,
                fp,
            );
            free(p_vec as *mut ::core::ffi::c_void);
            'port_c_scope_16939: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_17099: {
                        fwrite(
                            *CGlobals::natn.offset(ct_AN as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                    }
                    ct_AN += 1;
                }
            }
            'port_c_scope_16940: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_17064: {
                        fwrite(
                            *CGlobals::ncn.offset(ct_AN as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                            fp,
                        );
                    }
                    ct_AN += 1;
                }
            }
            fwrite(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            fwrite(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            fwrite(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            fwrite(
                &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            fwrite(
                &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            fwrite(
                &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                4 as size_t,
                fp,
            );
            'port_c_scope_16947: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_16951: {
                        fwrite(
                            *CGlobals::Gxyz.offset(ct_AN as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            4 as size_t,
                            fp,
                        );
                    }
                    ct_AN += 1;
                }
            }
        }
    }
    Tmp_Vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_13980: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_16489: {
                'port_c_scope_16490: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_16494: {
                            ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                            if myid == ID {
                                'port_c_scope_16498: {
                                    num = 0 as ::core::ffi::c_int;
                                    Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                    'port_c_scope_16578: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_16666: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wan2 =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                                if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_16672: {
                                                        'port_c_scope_16732: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_16736: {
                                                                    'port_c_scope_16737: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_16741: {
                                                                                *Tmp_Vec.offset(num as isize) = *(*(*(*(*CGlobals::H
                                                                                    .offset(spin as isize))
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
                                                } else {
                                                    'port_c_scope_16673: {
                                                        'port_c_scope_16674: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_16678: {
                                                                    'port_c_scope_16679: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_16683: {
                                                                                *Tmp_Vec.offset(num as isize) = *(*(*(*(*CGlobals::CntH
                                                                                    .offset(spin as isize))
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
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    if myid != Host_ID {
                                        'port_c_scope_16581: {
                                            MPI_Isend(
                                                &raw mut num as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                            MPI_Isend(
                                                Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                num,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                        }
                                    } else {
                                        'port_c_scope_16582: {
                                            fwrite(
                                                Tmp_Vec as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                num as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_16501: {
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
                                        Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        num,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        CGlobals::mpi_comm_level1,
                                        &raw mut stat,
                                    );
                                    fwrite(
                                        Tmp_Vec as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        num as size_t,
                                        fp,
                                    );
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_16141: {
            'port_c_scope_16142: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                    'port_c_scope_16146: {
                        'port_c_scope_16147: {
                            Gc_AN = 1 as ::core::ffi::c_int;
                            while Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_16151: {
                                    ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                                    if myid == ID {
                                        'port_c_scope_16155: {
                                            num = 0 as ::core::ffi::c_int;
                                            Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                            wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                            'port_c_scope_16235: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_16323: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wan2 = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        TNO2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wan2 as isize);
                                                        'port_c_scope_16327: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < TNO1 {
                                                                'port_c_scope_16331: {
                                                                    'port_c_scope_16332: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < TNO2 {
                                                                            'port_c_scope_16336: {
                                                                                *Tmp_Vec.offset(num as isize) = *(*(*(*(*CGlobals::iHNL
                                                                                    .offset(spin as isize))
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
                                            if myid != Host_ID {
                                                'port_c_scope_16238: {
                                                    MPI_Isend(
                                                        &raw mut num as *const ::core::ffi::c_void,
                                                        1 as ::core::ffi::c_int,
                                                        &raw mut CGlobals::ompi_mpi_int
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        CGlobals::mpi_comm_level1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                    MPI_Isend(
                                                        Tmp_Vec.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )
                                                            as *mut ::core::ffi::c_double
                                                            as *const ::core::ffi::c_void,
                                                        num,
                                                        &raw mut CGlobals::ompi_mpi_double
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        Host_ID,
                                                        tag,
                                                        CGlobals::mpi_comm_level1,
                                                        &raw mut request,
                                                    );
                                                    MPI_Wait(&raw mut request, &raw mut stat);
                                                }
                                            } else {
                                                'port_c_scope_16239: {
                                                    fwrite(
                                                        Tmp_Vec as *const ::core::ffi::c_void,
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        )
                                                            as size_t,
                                                        num as size_t,
                                                        fp,
                                                    );
                                                }
                                            }
                                        }
                                    } else if ID != myid && myid == Host_ID {
                                        'port_c_scope_16158: {
                                            MPI_Recv(
                                                &raw mut num as *mut ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut stat,
                                            );
                                            MPI_Recv(
                                                Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *mut ::core::ffi::c_void,
                                                num,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut stat,
                                            );
                                            fwrite(
                                                Tmp_Vec as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                num as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                                Gc_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    'port_c_scope_13982: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_15756: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                if myid == ID {
                    'port_c_scope_15760: {
                        num = 0 as ::core::ffi::c_int;
                        Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                        'port_c_scope_15840: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_15928: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    TNO2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                    if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                        'port_c_scope_15934: {
                                            'port_c_scope_15993: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < TNO1 {
                                                    'port_c_scope_15997: {
                                                        'port_c_scope_15998: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < TNO2 {
                                                                'port_c_scope_16002: {
                                                                    *Tmp_Vec.offset(num as isize) =
                                                                        *(*(*(*(*CGlobals::OLP
                                                                            .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
                                    } else {
                                        'port_c_scope_15935: {
                                            'port_c_scope_15936: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < TNO1 {
                                                    'port_c_scope_15940: {
                                                        'port_c_scope_15941: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < TNO2 {
                                                                'port_c_scope_15945: {
                                                                    *Tmp_Vec.offset(num as isize) =
                                                                        *(*(*(*(*CGlobals::CntOLP.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
                                    }
                                }
                                h_AN += 1;
                            }
                        }
                        if myid != Host_ID {
                            'port_c_scope_15843: {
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
                                    Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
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
                        } else {
                            'port_c_scope_15844: {
                                fwrite(
                                    Tmp_Vec as *const ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    num as size_t,
                                    fp,
                                );
                            }
                        }
                    }
                } else if ID != myid && myid == Host_ID {
                    'port_c_scope_15763: {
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
                            Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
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
                        fwrite(
                            Tmp_Vec as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            num as size_t,
                            fp,
                        );
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    let mut direction: ::core::ffi::c_int = 0;
    let mut order: ::core::ffi::c_int = 0;
    'port_c_scope_13984: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_15402: {
                'port_c_scope_15403: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_15407: {
                            'port_c_scope_15408: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_15412: {
                                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                                        if myid == ID {
                                            'port_c_scope_15416: {
                                                num = 0 as ::core::ffi::c_int;
                                                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                TNO1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_15496: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_15584: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            TNO2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            'port_c_scope_15588: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < TNO1 {
                                                                    'port_c_scope_15592: {
                                                                        'port_c_scope_15593: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < TNO2 {
                                                                                'port_c_scope_15597: {
                                                                                    *Tmp_Vec.offset(num as isize) = *(*(*(*(*(*OLPpo
                                                                                        .offset(direction as isize))
                                                                                        .offset(order as isize))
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
                                                if myid != Host_ID {
                                                    'port_c_scope_15499: {
                                                        MPI_Isend(
                                                            &raw mut num
                                                                as *const ::core::ffi::c_void,
                                                            1 as ::core::ffi::c_int,
                                                            &raw mut CGlobals::ompi_mpi_int
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            CGlobals::mpi_comm_level1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut stat);
                                                        MPI_Isend(
                                                            Tmp_Vec.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                                as *mut ::core::ffi::c_double
                                                                as *const ::core::ffi::c_void,
                                                            num,
                                                            &raw mut CGlobals::ompi_mpi_double
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            Host_ID,
                                                            tag,
                                                            CGlobals::mpi_comm_level1,
                                                            &raw mut request,
                                                        );
                                                        MPI_Wait(&raw mut request, &raw mut stat);
                                                    }
                                                } else {
                                                    'port_c_scope_15500: {
                                                        fwrite(
                                                            Tmp_Vec as *const ::core::ffi::c_void,
                                                            ::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t,
                                                            num as size_t,
                                                            fp,
                                                        );
                                                    }
                                                }
                                            }
                                        } else if ID != myid && myid == Host_ID {
                                            'port_c_scope_15419: {
                                                MPI_Recv(
                                                    &raw mut num as *mut ::core::ffi::c_void,
                                                    1 as ::core::ffi::c_int,
                                                    &raw mut CGlobals::ompi_mpi_int
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    CGlobals::mpi_comm_level1,
                                                    &raw mut stat,
                                                );
                                                MPI_Recv(
                                                    Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *mut ::core::ffi::c_void,
                                                    num,
                                                    &raw mut CGlobals::ompi_mpi_double
                                                        as *mut ::core::ffi::c_void
                                                        as MPI_Datatype,
                                                    ID,
                                                    tag,
                                                    CGlobals::mpi_comm_level1,
                                                    &raw mut stat,
                                                );
                                                fwrite(
                                                    Tmp_Vec as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_double>()
                                                        as size_t,
                                                    num as size_t,
                                                    fp,
                                                );
                                            }
                                        }
                                    }
                                    Gc_AN += 1;
                                }
                            }
                        }
                        order += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    'port_c_scope_13985: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_15065: {
                'port_c_scope_15066: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_15070: {
                            ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                            if myid == ID {
                                'port_c_scope_15074: {
                                    num = 0 as ::core::ffi::c_int;
                                    Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                    'port_c_scope_15154: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_15242: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wan2 =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                                'port_c_scope_15246: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < TNO1 {
                                                        'port_c_scope_15250: {
                                                            'port_c_scope_15251: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < TNO2 {
                                                                    'port_c_scope_15255: {
                                                                        *Tmp_Vec.offset(num as isize) = *(*(*(*(*OLPmo
                                                                            .offset(direction as isize))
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
                                    if myid != Host_ID {
                                        'port_c_scope_15157: {
                                            MPI_Isend(
                                                &raw mut num as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                            MPI_Isend(
                                                Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                num,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                        }
                                    } else {
                                        'port_c_scope_15158: {
                                            fwrite(
                                                Tmp_Vec as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                num as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_15077: {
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
                                        Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        num,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        CGlobals::mpi_comm_level1,
                                        &raw mut stat,
                                    );
                                    fwrite(
                                        Tmp_Vec as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        num as size_t,
                                        fp,
                                    );
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    'port_c_scope_13986: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14725: {
                'port_c_scope_14726: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_14730: {
                            ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                            if myid == ID {
                                'port_c_scope_14734: {
                                    num = 0 as ::core::ffi::c_int;
                                    Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                    'port_c_scope_14814: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_14902: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wan2 =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                                'port_c_scope_14906: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < TNO1 {
                                                        'port_c_scope_14910: {
                                                            'port_c_scope_14911: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < TNO2 {
                                                                    'port_c_scope_14915: {
                                                                        *Tmp_Vec.offset(num as isize) = *(*(*(*(*(*CGlobals::DM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(spin as isize))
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
                                    if myid != Host_ID {
                                        'port_c_scope_14817: {
                                            MPI_Isend(
                                                &raw mut num as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                            MPI_Isend(
                                                Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                num,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                        }
                                    } else {
                                        'port_c_scope_14818: {
                                            fwrite(
                                                Tmp_Vec as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                num as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_14737: {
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
                                        Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        num,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        CGlobals::mpi_comm_level1,
                                        &raw mut stat,
                                    );
                                    fwrite(
                                        Tmp_Vec as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        num as size_t,
                                        fp,
                                    );
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_13987: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_14362: {
                'port_c_scope_14363: {
                    Gc_AN = 1 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_14367: {
                            ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                            if myid == ID {
                                'port_c_scope_14371: {
                                    num = 0 as ::core::ffi::c_int;
                                    Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                    wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                    'port_c_scope_14461: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_14552: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wan2 =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                                                'port_c_scope_14556: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < TNO1 {
                                                        'port_c_scope_14560: {
                                                            'port_c_scope_14561: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < TNO2 {
                                                                    'port_c_scope_14565: {
                                                                        *Tmp_Vec.offset(num as isize) = *(*(*(*(*(*CGlobals::iDM
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(spin as isize))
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
                                    if myid != Host_ID {
                                        'port_c_scope_14464: {
                                            MPI_Isend(
                                                &raw mut num as *const ::core::ffi::c_void,
                                                1 as ::core::ffi::c_int,
                                                &raw mut CGlobals::ompi_mpi_int
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                            MPI_Isend(
                                                Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                                    as *mut ::core::ffi::c_double
                                                    as *const ::core::ffi::c_void,
                                                num,
                                                &raw mut CGlobals::ompi_mpi_double
                                                    as *mut ::core::ffi::c_void
                                                    as MPI_Datatype,
                                                Host_ID,
                                                tag,
                                                CGlobals::mpi_comm_level1,
                                                &raw mut request,
                                            );
                                            MPI_Wait(&raw mut request, &raw mut stat);
                                        }
                                    } else {
                                        'port_c_scope_14465: {
                                            fwrite(
                                                Tmp_Vec as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                num as size_t,
                                                fp,
                                            );
                                        }
                                    }
                                }
                            } else if ID != myid && myid == Host_ID {
                                'port_c_scope_14374: {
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
                                        Tmp_Vec.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        num,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        ID,
                                        tag,
                                        CGlobals::mpi_comm_level1,
                                        &raw mut stat,
                                    );
                                    fwrite(
                                        Tmp_Vec as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        num as size_t,
                                        fp,
                                    );
                                }
                            }
                        }
                        Gc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    free(Tmp_Vec as *mut ::core::ffi::c_void);
    if myid == Host_ID {
        'port_c_scope_14182: {
            if CGlobals::PeriodicGamma_flag == 1 as ::core::ffi::c_int {
                i_vec[0 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            } else {
                i_vec[0 as ::core::ffi::c_int as usize] = CGlobals::Solver;
            }
            fwrite(
                &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp,
            );
            d_vec[0 as ::core::ffi::c_int as usize] = CGlobals::ChemP;
            d_vec[1 as ::core::ffi::c_int as usize] = CGlobals::E_Temp * eV2Hartree;
            d_vec[2 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            d_vec[3 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
            d_vec[4 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
            d_vec[5 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
            d_vec[6 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
            d_vec[7 as ::core::ffi::c_int as usize] = CGlobals::dipole_moment
                [3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
            d_vec[8 as ::core::ffi::c_int as usize] = CGlobals::Total_Num_Electrons;
            d_vec[9 as ::core::ffi::c_int as usize] = CGlobals::Total_SpinS;
            fwrite(
                &raw mut d_vec as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                10 as size_t,
                fp,
            );
        }
    }
    if myid == Host_ID {
        'port_c_scope_13992: {
            if strcmp(
                inputfile,
                b"\0\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_14165: {
                    return;
                }
            }
            fp_inp =
                fopen(inputfile, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if !fp_inp.is_null() {
                'port_c_scope_14102: {
                    setvbuf(
                        fp_inp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    count = 0 as ::core::ffi::c_int;
                    while !fgets(
                        &raw mut strg as *mut ::core::ffi::c_char,
                        MAX_LINE_SIZE,
                        fp_inp,
                    )
                    .is_null()
                    {
                        'port_c_scope_14120: {
                            count += 1;
                        }
                    }
                    fclose(fp_inp);
                }
            } else {
                'port_c_scope_14103: {
                    printf(
                        b"error #1 in saving *.scfout\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            fp_inp =
                fopen(inputfile, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if !fp_inp.is_null() {
                'port_c_scope_13997: {
                    setvbuf(
                        fp_inp,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    i_vec[0 as ::core::ffi::c_int as usize] = count;
                    fwrite(
                        &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp,
                    );
                    while !fgets(
                        &raw mut strg as *mut ::core::ffi::c_char,
                        MAX_LINE_SIZE,
                        fp_inp,
                    )
                    .is_null()
                    {
                        'port_c_scope_14019: {
                            fwrite(
                                &raw mut strg as *mut ::core::ffi::c_char
                                    as *const ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                MAX_LINE_SIZE as size_t,
                                fp,
                            );
                        }
                    }
                    fclose(fp_inp);
                }
            } else {
                'port_c_scope_13998: {
                    printf(
                        b"error #1 in saving *.scfout\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
}
unsafe extern "C" fn Calc_OLPpo(mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double) {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Rnk: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut NumC: [::core::ffi::c_int; 4] = [0; 4];
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut M1: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut bc: ::core::ffi::c_double = 0.;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut xo: ::core::ffi::c_double = 0.;
    let mut yo: ::core::ffi::c_double = 0.;
    let mut zo: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ChiVx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_ChiVx: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVy: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVz: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_Orbs_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_OLPpox: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut TStime0: ::core::ffi::c_double = 0.;
    let mut TEtime0: ::core::ffi::c_double = 0.;
    let mut TStime1: ::core::ffi::c_double = 0.;
    let mut TEtime1: ::core::ffi::c_double = 0.;
    let mut TStime2: ::core::ffi::c_double = 0.;
    let mut TEtime2: ::core::ffi::c_double = 0.;
    let mut TStime3: ::core::ffi::c_double = 0.;
    let mut TEtime3: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    ChiVx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17478: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_19008: {
                let fresh16 = &raw mut *ChiVx.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17480: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18960: {
                let fresh17 = &raw mut *ChiVy.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17482: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18912: {
                let fresh18 = &raw mut *ChiVz.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_ChiVx = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVz = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_Orbs_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_OLPpox = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17488: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18808: {
                let fresh19 = &raw mut *tmp_OLPpox.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17490: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18760: {
                let fresh20 = &raw mut *tmp_OLPpoy.offset(i as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_17492: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_18712: {
                let fresh21 = &raw mut *tmp_OLPpoz.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    let mut order: ::core::ffi::c_int = 0;
    'port_c_scope_17494: {
        order = 0 as ::core::ffi::c_int;
        while order < CGlobals::order_max {
            'port_c_scope_17741: {
                'port_c_scope_17742: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_17746: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_17751: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_18386: {
                                        'port_c_scope_18387: {
                                            Nc = 0 as ::core::ffi::c_int;
                                            while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_18391: {
                                                    GNc = *(*CGlobals::GridListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    GRc = *(*CGlobals::CellListAtom
                                                        .offset(Mc_AN as isize))
                                                    .offset(Nc as isize);
                                                    Get_Grid_XYZ(
                                                        GNc,
                                                        &raw mut Cxyz as *mut ::core::ffi::c_double,
                                                    );
                                                    x = Cxyz[1 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                    y = Cxyz[2 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                    z = Cxyz[3 as ::core::ffi::c_int as usize]
                                                        + *(*CGlobals::atv.offset(GRc as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            )
                                                        - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            );
                                                    let mut power: ::core::ffi::c_int = 0;
                                                    let mut xn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    let mut yn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    let mut zn: ::core::ffi::c_double = 1
                                                        as ::core::ffi::c_int
                                                        as ::core::ffi::c_double;
                                                    'port_c_scope_18400: {
                                                        power = 0 as ::core::ffi::c_int;
                                                        while power <= order {
                                                            'port_c_scope_18500: {
                                                                xn *= x;
                                                                yn *= y;
                                                                zn *= z;
                                                            }
                                                            power += 1;
                                                        }
                                                    }
                                                    *(*ChiVx.offset(i as isize))
                                                        .offset(Nc as isize) = xn
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                    *(*ChiVy.offset(i as isize))
                                                        .offset(Nc as isize) = yn
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                    *(*ChiVz.offset(i as isize))
                                                        .offset(Nc as isize) = zn
                                                        * *(*(*CGlobals::Orbs_Grid
                                                            .offset(Mc_AN as isize))
                                                        .offset(Nc as isize))
                                                        .offset(i as isize)
                                                            as ::core::ffi::c_double;
                                                }
                                                Nc += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_17752: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_17777: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                        Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        'port_c_scope_17783: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_18263: {
                                                    'port_c_scope_18264: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_18268: {
                                                                *(*tmp_OLPpox.offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                *(*tmp_OLPpoy.offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                                *(*tmp_OLPpoz.offset(i as isize))
                                                                    .offset(j as isize) = 0.0f64;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_17784: {
                                            Nog = 0 as ::core::ffi::c_int;
                                            while Nog
                                                < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                            {
                                                'port_c_scope_17937: {
                                                    Nc = *(*(*CGlobals::GListTAtoms1
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Nog as isize);
                                                    Nh = *(*(*CGlobals::GListTAtoms2
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Nog as isize);
                                                    'port_c_scope_17940: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_18151: {
                                                                *tmp_ChiVx.offset(i as isize) =
                                                                    *(*ChiVx.offset(i as isize))
                                                                        .offset(Nc as isize);
                                                                *tmp_ChiVy.offset(i as isize) =
                                                                    *(*ChiVy.offset(i as isize))
                                                                        .offset(Nc as isize);
                                                                *tmp_ChiVz.offset(i as isize) =
                                                                    *(*ChiVz.offset(i as isize))
                                                                        .offset(Nc as isize);
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    if *CGlobals::G2ID.offset(Gh_AN as isize)
                                                        == myid
                                                    {
                                                        'port_c_scope_18059: {
                                                            'port_c_scope_18101: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < NO1 {
                                                                    'port_c_scope_18105: {
                                                                        *tmp_Orbs_Grid.offset(j as isize) = *(*(*CGlobals::Orbs_Grid
                                                                            .offset(Mh_AN as isize))
                                                                            .offset(Nh as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                    } else {
                                                        'port_c_scope_18060: {
                                                            'port_c_scope_18061: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < NO1 {
                                                                    'port_c_scope_18065: {
                                                                        *tmp_Orbs_Grid.offset(j as isize) = *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(Nog as isize))
                                                                            .offset(j as isize) as ::core::ffi::c_double;
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    'port_c_scope_17942: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < NO0 {
                                                            'port_c_scope_17946: {
                                                                tmpx =
                                                                    *tmp_ChiVx.offset(i as isize);
                                                                tmpy =
                                                                    *tmp_ChiVy.offset(i as isize);
                                                                tmpz =
                                                                    *tmp_ChiVz.offset(i as isize);
                                                                'port_c_scope_17950: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < NO1 {
                                                                        'port_c_scope_17954: {
                                                                            *(*tmp_OLPpox.offset(i as isize)).offset(j as isize)
                                                                                += tmpx * *tmp_Orbs_Grid.offset(j as isize);
                                                                            *(*tmp_OLPpoy.offset(i as isize)).offset(j as isize)
                                                                                += tmpy * *tmp_Orbs_Grid.offset(j as isize);
                                                                            *(*tmp_OLPpoz.offset(i as isize)).offset(j as isize)
                                                                                += tmpz * *tmp_Orbs_Grid.offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                Nog += 1;
                                            }
                                        }
                                        'port_c_scope_17785: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_17789: {
                                                    'port_c_scope_17790: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_17794: {
                                                                *(*(*(*(*(*OLPpo.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(order as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*tmp_OLPpox
                                                                    .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * CGlobals::GridVol;
                                                                *(*(*(*(*(*OLPpo.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(order as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*tmp_OLPpoy
                                                                    .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * CGlobals::GridVol;
                                                                *(*(*(*(*(*OLPpo.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(order as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) = *(*tmp_OLPpoz
                                                                    .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * CGlobals::GridVol;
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
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            order += 1;
        }
    }
    'port_c_scope_17495: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17715: {
                free(*ChiVx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVx as *mut ::core::ffi::c_void);
    'port_c_scope_17497: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17682: {
                free(*ChiVy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVy as *mut ::core::ffi::c_void);
    'port_c_scope_17499: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17649: {
                free(*ChiVz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVz as *mut ::core::ffi::c_void);
    free(tmp_ChiVx as *mut ::core::ffi::c_void);
    free(tmp_ChiVy as *mut ::core::ffi::c_void);
    free(tmp_ChiVz as *mut ::core::ffi::c_void);
    free(tmp_Orbs_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_17505: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17588: {
                free(*tmp_OLPpox.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpox as *mut ::core::ffi::c_void);
    'port_c_scope_17507: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17555: {
                free(*tmp_OLPpoy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoy as *mut ::core::ffi::c_void);
    'port_c_scope_17509: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_17521: {
                free(*tmp_OLPpoz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoz as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Calc_OLPmo(mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double) {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Rnk: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut NumC: [::core::ffi::c_int; 4] = [0; 4];
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut M1: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut bc: ::core::ffi::c_double = 0.;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut xo: ::core::ffi::c_double = 0.;
    let mut yo: ::core::ffi::c_double = 0.;
    let mut zo: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut dorbs: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_ChiVx: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVy: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVz: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_Orbs_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_OLP_px: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLP_py: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLP_pz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut TStime0: ::core::ffi::c_double = 0.;
    let mut TEtime0: ::core::ffi::c_double = 0.;
    let mut TStime1: ::core::ffi::c_double = 0.;
    let mut TEtime1: ::core::ffi::c_double = 0.;
    let mut TStime2: ::core::ffi::c_double = 0.;
    let mut TEtime2: ::core::ffi::c_double = 0.;
    let mut TStime3: ::core::ffi::c_double = 0.;
    let mut TEtime3: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dorbs = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10472: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_12028: {
                let fresh0 = &raw mut *dorbs.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10474: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11980: {
                let fresh1 = &raw mut *ChiVx.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10476: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11932: {
                let fresh2 = &raw mut *ChiVy.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10478: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11884: {
                let fresh3 = &raw mut *ChiVz.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_ChiVx = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVz = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_Orbs_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_OLP_px = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10484: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11780: {
                let fresh4 = &raw mut *tmp_OLP_px.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLP_py = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10486: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11732: {
                let fresh5 = &raw mut *tmp_OLP_py.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLP_pz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10488: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_11683: {
                let fresh6 = &raw mut *tmp_OLP_pz.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_10489: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_10768: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                'port_c_scope_10773: {
                    Nc = 0 as ::core::ffi::c_int;
                    while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                        'port_c_scope_11406: {
                            GNc = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                .offset(Nc as isize);
                            GRc = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                .offset(Nc as isize);
                            Get_Grid_XYZ(GNc, &raw mut Cxyz as *mut ::core::ffi::c_double);
                            x = Cxyz[1 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            y = Cxyz[2 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            z = Cxyz[3 as ::core::ffi::c_int as usize]
                                + *(*CGlobals::atv.offset(GRc as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                            Get_dOrbitals(Cwan, x, y, z, dorbs);
                            'port_c_scope_11414: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_11418: {
                                        *(*ChiVx.offset(i as isize)).offset(Nc as isize) =
                                            -*(*dorbs.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(i as isize);
                                        *(*ChiVy.offset(i as isize)).offset(Nc as isize) =
                                            -*(*dorbs.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(i as isize);
                                        *(*ChiVz.offset(i as isize)).offset(Nc as isize) =
                                            -*(*dorbs.offset(3 as ::core::ffi::c_int as isize))
                                                .offset(i as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                        Nc += 1;
                    }
                }
                'port_c_scope_10774: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_10805: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                            Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                            'port_c_scope_10811: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_11282: {
                                        'port_c_scope_11283: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_11287: {
                                                    *(*tmp_OLP_px.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLP_py.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLP_pz.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_10812: {
                                Nog = 0 as ::core::ffi::c_int;
                                while Nog
                                    < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                        .offset(h_AN as isize)
                                {
                                    'port_c_scope_10955: {
                                        Nc = *(*(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        Nh = *(*(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        'port_c_scope_10958: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_11170: {
                                                    *tmp_ChiVx.offset(i as isize) = *(*ChiVx
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVy.offset(i as isize) = *(*ChiVy
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVz.offset(i as isize) = *(*ChiVz
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                            'port_c_scope_11077: {
                                                'port_c_scope_11119: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_11123: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mh_AN as isize))
                                                                .offset(Nh as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_11078: {
                                                'port_c_scope_11079: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_11083: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(Nog as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                        'port_c_scope_10960: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_10964: {
                                                    tmpx = *tmp_ChiVx.offset(i as isize);
                                                    tmpy = *tmp_ChiVy.offset(i as isize);
                                                    tmpz = *tmp_ChiVz.offset(i as isize);
                                                    'port_c_scope_10968: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_10972: {
                                                                *(*tmp_OLP_px
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpx
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLP_py
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpy
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLP_pz
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpz
                                                                    * *tmp_Orbs_Grid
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
                                    Nog += 1;
                                }
                            }
                            'port_c_scope_10813: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_10817: {
                                        'port_c_scope_10818: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_10822: {
                                                    *(*(*(*(*OLPmo.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = -*(*tmp_OLP_px
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*(*OLPmo.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = -*(*tmp_OLP_py
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*(*OLPmo.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = -*(*tmp_OLP_pz
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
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
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_10490: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_10746: {
                free(*dorbs.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(dorbs as *mut ::core::ffi::c_void);
    'port_c_scope_10492: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10713: {
                free(*ChiVx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVx as *mut ::core::ffi::c_void);
    'port_c_scope_10494: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10680: {
                free(*ChiVy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVy as *mut ::core::ffi::c_void);
    'port_c_scope_10496: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10647: {
                free(*ChiVz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVz as *mut ::core::ffi::c_void);
    free(tmp_ChiVx as *mut ::core::ffi::c_void);
    free(tmp_ChiVy as *mut ::core::ffi::c_void);
    free(tmp_ChiVz as *mut ::core::ffi::c_void);
    free(tmp_Orbs_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_10502: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10586: {
                free(*tmp_OLP_px.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLP_px as *mut ::core::ffi::c_void);
    'port_c_scope_10504: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10553: {
                free(*tmp_OLP_py.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLP_py as *mut ::core::ffi::c_void);
    'port_c_scope_10506: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_10519: {
                free(*tmp_OLP_pz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLP_pz as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Calc_OLPpo2() {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut NO0: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut spinmax: ::core::ffi::c_int = 0;
    let mut Rnh: ::core::ffi::c_int = 0;
    let mut Rnk: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut NumC: [::core::ffi::c_int; 4] = [0; 4];
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut M1: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut GNc: ::core::ffi::c_int = 0;
    let mut GRc: ::core::ffi::c_int = 0;
    let mut Nog: ::core::ffi::c_int = 0;
    let mut Nh: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut XC_P_switch: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dy: ::core::ffi::c_double = 0.;
    let mut dz: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut bc: ::core::ffi::c_double = 0.;
    let mut dv: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut xo: ::core::ffi::c_double = 0.;
    let mut yo: ::core::ffi::c_double = 0.;
    let mut zo: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ChiVx: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ChiVz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_ChiVx: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVy: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ChiVz: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_Orbs_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_OLPpox: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp_OLPpoz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut TStime0: ::core::ffi::c_double = 0.;
    let mut TEtime0: ::core::ffi::c_double = 0.;
    let mut TStime1: ::core::ffi::c_double = 0.;
    let mut TEtime1: ::core::ffi::c_double = 0.;
    let mut TStime2: ::core::ffi::c_double = 0.;
    let mut TEtime2: ::core::ffi::c_double = 0.;
    let mut TStime3: ::core::ffi::c_double = 0.;
    let mut TEtime3: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    ChiVx = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25907: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27361: {
                let fresh55 = &raw mut *ChiVx.offset(i as isize);
                *fresh55 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25909: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27313: {
                let fresh56 = &raw mut *ChiVy.offset(i as isize);
                *fresh56 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ChiVz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25911: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27265: {
                let fresh57 = &raw mut *ChiVz.offset(i as isize);
                *fresh57 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[11 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_ChiVx = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVy = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ChiVz = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_Orbs_Grid = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_OLPpox = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25917: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27161: {
                let fresh58 = &raw mut *tmp_OLPpox.offset(i as isize);
                *fresh58 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoy = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25919: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27113: {
                let fresh59 = &raw mut *tmp_OLPpoy.offset(i as isize);
                *fresh59 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    tmp_OLPpoz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25921: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_27065: {
                let fresh60 = &raw mut *tmp_OLPpoz.offset(i as isize);
                *fresh60 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    'port_c_scope_25922: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_26169: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                NO0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                'port_c_scope_26174: {
                    i = 0 as ::core::ffi::c_int;
                    while i < NO0 {
                        'port_c_scope_26787: {
                            'port_c_scope_26788: {
                                Nc = 0 as ::core::ffi::c_int;
                                while Nc < *CGlobals::GridN_Atom.offset(Gc_AN as isize) {
                                    'port_c_scope_26792: {
                                        GNc = *(*CGlobals::GridListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        GRc = *(*CGlobals::CellListAtom.offset(Mc_AN as isize))
                                            .offset(Nc as isize);
                                        Get_Grid_XYZ(
                                            GNc,
                                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                                        );
                                        x = Cxyz[1 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                        y = Cxyz[2 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(2 as ::core::ffi::c_int as isize);
                                        z = Cxyz[3 as ::core::ffi::c_int as usize]
                                            + *(*CGlobals::atv.offset(GRc as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                            - *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                                .offset(3 as ::core::ffi::c_int as isize);
                                        *(*ChiVx.offset(i as isize)).offset(Nc as isize) = x
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                        *(*ChiVy.offset(i as isize)).offset(Nc as isize) = y
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                        *(*ChiVz.offset(i as isize)).offset(Nc as isize) = z
                                            * *(*(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                                .offset(Nc as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_double;
                                    }
                                    Nc += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_26175: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_26200: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                            Rnh = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            NO1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                            'port_c_scope_26206: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_26664: {
                                        'port_c_scope_26665: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_26669: {
                                                    *(*tmp_OLPpox.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLPpoy.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                    *(*tmp_OLPpoz.offset(i as isize))
                                                        .offset(j as isize) = 0.0f64;
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_26207: {
                                Nog = 0 as ::core::ffi::c_int;
                                while Nog
                                    < *(*CGlobals::NumOLG.offset(Mc_AN as isize))
                                        .offset(h_AN as isize)
                                {
                                    'port_c_scope_26338: {
                                        Nc = *(*(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        Nh = *(*(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(Nog as isize);
                                        'port_c_scope_26341: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_26552: {
                                                    *tmp_ChiVx.offset(i as isize) = *(*ChiVx
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVy.offset(i as isize) = *(*ChiVy
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                    *tmp_ChiVz.offset(i as isize) = *(*ChiVz
                                                        .offset(i as isize))
                                                    .offset(Nc as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                        if *CGlobals::G2ID.offset(Gh_AN as isize) == myid {
                                            'port_c_scope_26460: {
                                                'port_c_scope_26502: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_26506: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*CGlobals::Orbs_Grid
                                                                    .offset(Mh_AN as isize))
                                                                .offset(Nh as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_26461: {
                                                'port_c_scope_26462: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < NO1 {
                                                        'port_c_scope_26466: {
                                                            *tmp_Orbs_Grid.offset(j as isize) =
                                                                *(*(*(*CGlobals::Orbs_Grid_FNAN
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(Nog as isize))
                                                                .offset(j as isize)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                        'port_c_scope_26343: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < NO0 {
                                                'port_c_scope_26347: {
                                                    tmpx = *tmp_ChiVx.offset(i as isize);
                                                    tmpy = *tmp_ChiVy.offset(i as isize);
                                                    tmpz = *tmp_ChiVz.offset(i as isize);
                                                    'port_c_scope_26351: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < NO1 {
                                                            'port_c_scope_26355: {
                                                                *(*tmp_OLPpox
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpx
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLPpoy
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpy
                                                                    * *tmp_Orbs_Grid
                                                                        .offset(j as isize);
                                                                *(*tmp_OLPpoz
                                                                    .offset(i as isize))
                                                                .offset(j as isize) += tmpz
                                                                    * *tmp_Orbs_Grid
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
                                    Nog += 1;
                                }
                            }
                            'port_c_scope_26208: {
                                i = 0 as ::core::ffi::c_int;
                                while i < NO0 {
                                    'port_c_scope_26212: {
                                        'port_c_scope_26213: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < NO1 {
                                                'port_c_scope_26217: {
                                                    *(*(*(*CGlobals::OLPpox
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpox
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*CGlobals::OLPpoy
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpoy
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
                                                    *(*(*(*CGlobals::OLPpoz
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*tmp_OLPpoz
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        * CGlobals::GridVol;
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
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_25923: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_26143: {
                free(*ChiVx.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVx as *mut ::core::ffi::c_void);
    'port_c_scope_25925: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_26110: {
                free(*ChiVy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVy as *mut ::core::ffi::c_void);
    'port_c_scope_25927: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_26077: {
                free(*ChiVz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ChiVz as *mut ::core::ffi::c_void);
    free(tmp_ChiVx as *mut ::core::ffi::c_void);
    free(tmp_ChiVy as *mut ::core::ffi::c_void);
    free(tmp_ChiVz as *mut ::core::ffi::c_void);
    free(tmp_Orbs_Grid as *mut ::core::ffi::c_void);
    'port_c_scope_25933: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_26016: {
                free(*tmp_OLPpox.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpox as *mut ::core::ffi::c_void);
    'port_c_scope_25935: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_25983: {
                free(*tmp_OLPpoy.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoy as *mut ::core::ffi::c_void);
    'port_c_scope_25937: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
            'port_c_scope_25949: {
                free(*tmp_OLPpoz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_OLPpoz as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Calc_OLP_r(
    mut option_OLPpo: ::core::ffi::c_int,
    mut myid0: ::core::ffi::c_int,
) {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    CGlobals::OLPpox = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20405: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27912: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_28054: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_28055: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh22 = &raw mut *CGlobals::OLPpox.offset(Mc_AN as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_27915: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_27919: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_27979: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_27980: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh23 = &raw mut *(*CGlobals::OLPpox.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh23 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27922: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_27926: {
                                        let fresh24 = &raw mut *(*(*CGlobals::OLPpox
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh24 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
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
    CGlobals::OLPpoy = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20408: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27699: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_27841: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_27842: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh25 = &raw mut *CGlobals::OLPpoy.offset(Mc_AN as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_27702: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_27706: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_27766: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_27767: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh26 = &raw mut *(*CGlobals::OLPpoy.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh26 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27709: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_27713: {
                                        let fresh27 = &raw mut *(*(*CGlobals::OLPpoy
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh27 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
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
    CGlobals::OLPpoz = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20411: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_27477: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_27627: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_27628: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh28 = &raw mut *CGlobals::OLPpoz.offset(Mc_AN as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_27480: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_27484: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_27549: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_27550: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh29 = &raw mut *(*CGlobals::OLPpoz.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh29 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27487: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_27491: {
                                        let fresh30 = &raw mut *(*(*CGlobals::OLPpoz
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh30 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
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
    if option_OLPpo == 1 as ::core::ffi::c_int {
        Calc_OLPpo2();
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_22941: {
            broadcast_H_matrix_elements_to_all_processes(myid0);
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_22944: {
            broadcast_Hnoncol_matrix_elements_to_all_processes(myid0);
        }
    }
    broadcast_S_matrix_elements_to_all_processes(myid0);
    broadcast_Position_matrix_elements_to_all_processes(myid0);
}
#[no_mangle]
pub unsafe extern "C" fn free_OLP_r() {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28127: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_29935: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_30055: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_30056: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_29937: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_29952: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_30002: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_30003: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_29954: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_29973: {
                                        free(
                                            *(*(*CGlobals::OLPpox.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpox.offset(Mc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpox.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(CGlobals::OLPpox as *mut ::core::ffi::c_void);
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28130: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_29752: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_29872: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_29873: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_29754: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_29769: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29819: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_29820: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_29771: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_29790: {
                                        free(
                                            *(*(*CGlobals::OLPpoy.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpoy.offset(Mc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpoy.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(CGlobals::OLPpoy as *mut ::core::ffi::c_void);
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28133: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_29560: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_29688: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_29689: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_29562: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_29578: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29631: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_29632: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_29580: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_29600: {
                                        free(
                                            *(*(*CGlobals::OLPpoz.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpoz.offset(Mc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpoz.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(CGlobals::OLPpoz as *mut ::core::ffi::c_void);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_28873: {
            free_Hcol_all_matrix_elements();
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_28876: {
            free_Hnoncol_all_matrix_elements();
        }
    }
    free_S_all_matrix_elements();
    free_Position_all_matrix_elements();
}
unsafe extern "C" fn free_Hcol_all_matrix_elements() {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_29324: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_29335: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_29337: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_29353: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29492: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_29493: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_29355: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_29375: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_29436: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_29437: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_29377: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_29401: {
                                                    free(
                                                        *(*(*(*CGlobals::H_all.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::H_all.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::H_all.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::H_all.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::H_all as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_Hnoncol_all_matrix_elements() {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_28885: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_29114: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_29116: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_29131: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29263: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_29264: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_29133: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_29152: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_29210: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_29211: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_29154: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_29177: {
                                                    free(
                                                        *(*(*(*CGlobals::H_all.offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::H_all.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::H_all.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::H_all.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::H_all as *mut ::core::ffi::c_void);
    'port_c_scope_28887: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch {
            'port_c_scope_28898: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_28900: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_28916: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_29055: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_29056: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_28918: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_28938: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_28999: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_29000: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_28940: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_28964: {
                                                    free(
                                                        *(*(*(*CGlobals::iH_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::iH_all.offset(k as isize))
                                                .offset(Gc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::iH_all.offset(k as isize)).offset(Gc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Gc_AN += 1;
                    }
                }
                free(*CGlobals::iH_all.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::iH_all as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_S_all_matrix_elements() {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28678: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_28689: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_28823: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else if Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_28826: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_28691: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_28707: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_28760: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else if Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_28763: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_28709: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_28729: {
                                        free(
                                            *(*(*CGlobals::OLP_all.offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLP_all.offset(Gc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLP_all.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::OLP_all as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_Position_all_matrix_elements() {
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28145: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_28510: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_28630: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_28631: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_28512: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_28527: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_28577: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_28578: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_28529: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_28548: {
                                        free(
                                            *(*(*CGlobals::OLPpox_all.offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpox_all.offset(Gc_AN as isize))
                                    .offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpox_all.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::OLPpox_all as *mut ::core::ffi::c_void);
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28148: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_28340: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_28460: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_28461: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_28342: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_28357: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_28407: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_28408: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_28359: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_28378: {
                                        free(
                                            *(*(*CGlobals::OLPpoy_all.offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpoy_all.offset(Gc_AN as isize))
                                    .offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpoy_all.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::OLPpoy_all as *mut ::core::ffi::c_void);
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_28151: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_28162: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_28289: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_28290: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_28164: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_28180: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_28233: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_28234: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_28182: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_28202: {
                                        free(
                                            *(*(*CGlobals::OLPpoz_all.offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpoz_all.offset(Gc_AN as isize))
                                    .offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLPpoz_all.offset(Gc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Gc_AN += 1;
        }
    }
    free(CGlobals::OLPpoz_all as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn broadcast_H_matrix_elements_to_all_processes(
    mut myid0: ::core::ffi::c_int,
) {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    count = 0 as ::core::ffi::c_int;
    CGlobals::H_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24882: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_25574: {
                let fresh51 = &raw mut *CGlobals::H_all.offset(k as isize);
                *fresh51 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_25577: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_25581: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_25776: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_25777: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh52 = &raw mut *(*CGlobals::H_all.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh52 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_25584: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_25588: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25697: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_25698: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh53 = &raw mut *(*(*CGlobals::H_all
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh53 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_25591: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_25595: {
                                                    let fresh54 =
                                                        &raw mut *(*(*(*CGlobals::H_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh54 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_25597: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            *(*(*(*(*CGlobals::H_all
                                                                .offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            j += 1;
                                                        }
                                                    }
                                                    count += tno1;
                                                }
                                                i += 1;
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
            }
            k += 1;
        }
    }
    'port_c_scope_24883: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_25371: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_25373: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_25377: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_25509: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_25510: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_25379: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_25383: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25456: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_25457: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_25385: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_25389: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        *(*(*(*(*CGlobals::H_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) =
                                                            *(*(*(*(*CGlobals::H
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                        j += 1;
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
    let mut H_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut collected_H_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    )
        as *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_24887: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_25190: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_25192: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_25196: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_25316: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_25317: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_25198: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_25202: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25263: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_25264: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_25204: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_25208: {
                                                    'port_c_scope_25209: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_25213: {
                                                                *H_all_1DArray
                                                                    .offset(count as isize) =
                                                                    *(*(*(*(*CGlobals::H_all
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Allreduce(
        H_all_1DArray as *const ::core::ffi::c_void,
        collected_H_all_1DArray as *mut ::core::ffi::c_void,
        count,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_24893: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_24956: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_24958: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_24962: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_25091: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_25092: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_24964: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_24968: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25036: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_25037: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_24970: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_24974: {
                                                    'port_c_scope_24975: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_24979: {
                                                                *(*(*(*(*CGlobals::H_all
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *collected_H_all_1DArray
                                                                        .offset(count as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(H_all_1DArray as *mut ::core::ffi::c_void);
    free(collected_H_all_1DArray as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid0 == Host_ID {
        'port_c_scope_24899: {
            printf(b" Broadcast H matrix elements.\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn broadcast_Hnoncol_matrix_elements_to_all_processes(
    mut myid0: ::core::ffi::c_int,
) {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    count = 0 as ::core::ffi::c_int;
    CGlobals::H_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_22957: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_24581: {
                let fresh43 = &raw mut *CGlobals::H_all.offset(k as isize);
                *fresh43 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_24584: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_24588: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_24783: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_24784: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh44 = &raw mut *(*CGlobals::H_all.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh44 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_24591: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_24595: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24704: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24705: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh45 = &raw mut *(*(*CGlobals::H_all
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh45 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_24598: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_24602: {
                                                    let fresh46 =
                                                        &raw mut *(*(*(*CGlobals::H_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh46 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_24604: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            *(*(*(*(*CGlobals::H_all
                                                                .offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            j += 1;
                                                        }
                                                    }
                                                    count += tno1;
                                                }
                                                i += 1;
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
            }
            k += 1;
        }
    }
    'port_c_scope_22958: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_24379: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_24381: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_24385: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_24516: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_24517: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_24387: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_24391: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24463: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24464: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_24393: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_24397: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        *(*(*(*(*CGlobals::H_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) =
                                                            *(*(*(*(*CGlobals::H
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                        j += 1;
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
    let mut H_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut collected_H_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    )
        as *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_22962: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_24198: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_24200: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_24204: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_24324: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_24325: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_24206: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_24210: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24271: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24272: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_24212: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_24216: {
                                                    'port_c_scope_24217: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_24221: {
                                                                *H_all_1DArray
                                                                    .offset(count as isize) =
                                                                    *(*(*(*(*CGlobals::H_all
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Allreduce(
        H_all_1DArray as *const ::core::ffi::c_void,
        collected_H_all_1DArray as *mut ::core::ffi::c_void,
        count,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_22968: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_23973: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_23975: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_23979: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_24100: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_24101: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_23981: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_23985: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24047: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_24048: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_23987: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_23991: {
                                                    'port_c_scope_23992: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_23996: {
                                                                *(*(*(*(*CGlobals::H_all
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *collected_H_all_1DArray
                                                                        .offset(count as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(H_all_1DArray as *mut ::core::ffi::c_void);
    free(collected_H_all_1DArray as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    count = 0 as ::core::ffi::c_int;
    CGlobals::iH_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::SpinP_switch as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_22974: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch {
            'port_c_scope_23649: {
                let fresh47 = &raw mut *CGlobals::iH_all.offset(k as isize);
                *fresh47 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_23652: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_23656: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_23851: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_23852: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh48 = &raw mut *(*CGlobals::iH_all.offset(k as isize))
                                .offset(Gc_AN as isize);
                            *fresh48 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_23659: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_23663: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_23772: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_23773: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh49 = &raw mut *(*(*CGlobals::iH_all
                                            .offset(k as isize))
                                        .offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh49 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_23666: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_23670: {
                                                    let fresh50 =
                                                        &raw mut *(*(*(*CGlobals::iH_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh50 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_23672: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            *(*(*(*(*CGlobals::iH_all
                                                                .offset(k as isize))
                                                            .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = 0.0f64;
                                                            j += 1;
                                                        }
                                                    }
                                                    count += tno1;
                                                }
                                                i += 1;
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
            }
            k += 1;
        }
    }
    'port_c_scope_22975: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch {
            'port_c_scope_23446: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_23448: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_23452: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_23584: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_23585: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_23454: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_23458: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_23531: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_23532: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_23460: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_23464: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno1 {
                                                        *(*(*(*(*CGlobals::iH_all
                                                            .offset(k as isize))
                                                        .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize) =
                                                            *(*(*(*(*CGlobals::iHNL
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                        j += 1;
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
    let mut iH_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut collected_iH_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    )
        as *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_22979: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch {
            'port_c_scope_23265: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_23267: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_23271: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_23391: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_23392: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_23273: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_23277: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_23338: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_23339: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_23279: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_23283: {
                                                    'port_c_scope_23284: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_23288: {
                                                                *iH_all_1DArray
                                                                    .offset(count as isize) =
                                                                    *(*(*(*(*CGlobals::iH_all
                                                                        .offset(k as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    MPI_Allreduce(
        iH_all_1DArray as *const ::core::ffi::c_void,
        collected_iH_all_1DArray as *mut ::core::ffi::c_void,
        count,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    count = 0 as ::core::ffi::c_int;
    'port_c_scope_22982: {
        k = 0 as ::core::ffi::c_int;
        while k < CGlobals::SpinP_switch {
            'port_c_scope_23046: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_23048: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_23052: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_23182: {
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_23183: {
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_23054: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_23058: {
                                        if Gc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_23127: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_23128: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_23060: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_23064: {
                                                    'port_c_scope_23065: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_23069: {
                                                                *(*(*(*(*CGlobals::iH_all
                                                                    .offset(k as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *collected_iH_all_1DArray
                                                                        .offset(count as isize);
                                                                count += 1;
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
                        Gc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    free(iH_all_1DArray as *mut ::core::ffi::c_void);
    free(collected_iH_all_1DArray as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid0 == Host_ID {
        'port_c_scope_22988: {
            printf(
                b" Broadcast H(noncol) matrix elements.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn broadcast_S_matrix_elements_to_all_processes(
    mut myid0: ::core::ffi::c_int,
) {
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut count: ::core::ffi::c_int = 0;
    CGlobals::OLP_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_22019: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_22690: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_22876: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else if Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_22879: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                let fresh40 = &raw mut *CGlobals::OLP_all.offset(Gc_AN as isize);
                *fresh40 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_22693: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_22697: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_22794: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else if Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_22797: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            let fresh41 = &raw mut *(*CGlobals::OLP_all.offset(Gc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh41 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_22700: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_22704: {
                                        let fresh42 = &raw mut *(*(*CGlobals::OLP_all
                                            .offset(Gc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh42 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_22706: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*CGlobals::OLP_all
                                                    .offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                                j += 1;
                                            }
                                        }
                                        count += tno1;
                                    }
                                    i += 1;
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
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_22021: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_22501: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_22633: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_22634: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_22503: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_22507: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_22580: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_22581: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_22509: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_22513: {
                                        'port_c_scope_22514: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_22518: {
                                                    *(*(*(*CGlobals::OLP_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*(*CGlobals::OLP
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
    let mut OLP_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut collected_OLP_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(count as size_t),
    )
        as *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_22026: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_22325: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_22448: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else if Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_22451: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_22327: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_22331: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_22388: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else if Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_22391: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_22333: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_22337: {
                                        'port_c_scope_22338: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_22342: {
                                                    *OLP_all_1DArray.offset(count as isize) =
                                                        *(*(*(*CGlobals::OLP_all
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    count += 1;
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
            Gc_AN += 1;
        }
    }
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Allreduce(
        OLP_all_1DArray as *const ::core::ffi::c_void,
        collected_OLP_all_1DArray as *mut ::core::ffi::c_void,
        count,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    count = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_22033: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_22097: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_22228: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else if Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_22231: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_22099: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_22103: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_22167: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else if Gc_AN <= CGlobals::atomnum {
                                'port_c_scope_22170: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_22105: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_22109: {
                                        'port_c_scope_22110: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_22114: {
                                                    *(*(*(*CGlobals::OLP_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *collected_OLP_all_1DArray
                                                            .offset(count as isize);
                                                    count += 1;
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
            Gc_AN += 1;
        }
    }
    free(OLP_all_1DArray as *mut ::core::ffi::c_void);
    free(collected_OLP_all_1DArray as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid0 == Host_ID {
        'port_c_scope_22039: {
            printf(b" Broadcast S matrix elements.\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn broadcast_Position_matrix_elements_to_all_processes(
    mut myid0: ::core::ffi::c_int,
) {
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut count1: ::core::ffi::c_int = 0;
    let mut count2: ::core::ffi::c_int = 0;
    let mut count3: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut total_count: ::core::ffi::c_int = 0;
    CGlobals::OLPpox_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    count1 = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20429: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_21770: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_21949: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_21950: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh31 = &raw mut *CGlobals::OLPpox_all.offset(Gc_AN as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_21773: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_21777: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21874: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21875: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh32 = &raw mut *(*CGlobals::OLPpox_all.offset(Gc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh32 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21780: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_21784: {
                                        let fresh33 = &raw mut *(*(*CGlobals::OLPpox_all
                                            .offset(Gc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh33 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_21786: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*CGlobals::OLPpox_all
                                                    .offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                                j += 1;
                                            }
                                        }
                                        count1 += tno1;
                                    }
                                    i += 1;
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
    CGlobals::OLPpoy_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    count2 = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20433: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_21530: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_21709: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_21710: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh34 = &raw mut *CGlobals::OLPpoy_all.offset(Gc_AN as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_21533: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_21537: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21634: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21635: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh35 = &raw mut *(*CGlobals::OLPpoy_all.offset(Gc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh35 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21540: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_21544: {
                                        let fresh36 = &raw mut *(*(*CGlobals::OLPpoy_all
                                            .offset(Gc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh36 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_21546: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*CGlobals::OLPpoy_all
                                                    .offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                                j += 1;
                                            }
                                        }
                                        count2 += tno1;
                                    }
                                    i += 1;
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
    CGlobals::OLPpoz_all = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    count3 = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20437: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_21290: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_21469: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_21470: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                let fresh37 = &raw mut *CGlobals::OLPpoz_all.offset(Gc_AN as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_21293: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_21297: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21394: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21395: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            let fresh38 = &raw mut *(*CGlobals::OLPpoz_all.offset(Gc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh38 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21300: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_21304: {
                                        let fresh39 = &raw mut *(*(*CGlobals::OLPpoz_all
                                            .offset(Gc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh39 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_21306: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*CGlobals::OLPpoz_all
                                                    .offset(Gc_AN as isize))
                                                .offset(h_AN as isize))
                                                .offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                                j += 1;
                                            }
                                        }
                                        count3 += tno1;
                                    }
                                    i += 1;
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
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20439: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_21033: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_21233: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_21234: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_21035: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_21039: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21180: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21181: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_21041: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_21045: {
                                        'port_c_scope_21046: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_21050: {
                                                    *(*(*(*CGlobals::OLPpox_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*CGlobals::OLPpox
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*(*(*CGlobals::OLPpoy_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*CGlobals::OLPpoy
                                                            .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *(*(*(*CGlobals::OLPpoz_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *(*(*(*CGlobals::OLPpoz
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
    total_count = count1 + count2 + count3;
    let mut OLPpoxyz_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(total_count as size_t),
    ) as *mut ::core::ffi::c_double;
    let mut collected_OLPpoxyz_all_1DArray: *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(total_count as size_t),
    )
        as *mut ::core::ffi::c_double;
    count = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20445: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_20800: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_20975: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_20976: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_20802: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_20806: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_20922: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_20923: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_20808: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_20812: {
                                        'port_c_scope_20813: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_20817: {
                                                    *OLPpoxyz_all_1DArray.offset(count as isize) =
                                                        *(*(*(*CGlobals::OLPpox_all
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *OLPpoxyz_all_1DArray
                                                        .offset((count + count1) as isize) =
                                                        *(*(*(*CGlobals::OLPpoy_all
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                    *OLPpoxyz_all_1DArray.offset(
                                                        (count + count1 + count2) as isize,
                                                    ) = *(*(*(*CGlobals::OLPpoz_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    count += 1;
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
            Gc_AN += 1;
        }
    }
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Allreduce(
        OLPpoxyz_all_1DArray as *const ::core::ffi::c_void,
        collected_OLPpoxyz_all_1DArray as *mut ::core::ffi::c_void,
        total_count,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    count = 0 as ::core::ffi::c_int;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_20452: {
        Gc_AN = 0 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_20517: {
                if Gc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_20706: {
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_20707: {
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_20519: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_20523: {
                            if Gc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_20651: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_20652: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_20525: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_20529: {
                                        'port_c_scope_20530: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_20534: {
                                                    *(*(*(*CGlobals::OLPpox_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *collected_OLPpoxyz_all_1DArray
                                                            .offset(count as isize);
                                                    *(*(*(*CGlobals::OLPpoy_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *collected_OLPpoxyz_all_1DArray
                                                            .offset((count + count1) as isize);
                                                    *(*(*(*CGlobals::OLPpoz_all
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) =
                                                        *collected_OLPpoxyz_all_1DArray.offset(
                                                            (count + count1 + count2) as isize,
                                                        );
                                                    count += 1;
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
            Gc_AN += 1;
        }
    }
    free(OLPpoxyz_all_1DArray as *mut ::core::ffi::c_void);
    free(collected_OLPpoxyz_all_1DArray as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid0 == Host_ID {
        'port_c_scope_20458: {
            printf(
                b" Broadcast Position matrix elements.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
}

pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, ompi_predefined_op_t, EXX_t,
        MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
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
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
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
        pub(super) static mut Ukc: ::core::ffi::c_double;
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
        pub(super) static mut Uhub: ::core::ffi::c_double;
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
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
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
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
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
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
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
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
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
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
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
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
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
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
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
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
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
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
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
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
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
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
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
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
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
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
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
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
    pub static mut order_max: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_e: [::core::ffi::c_int; 2];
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
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_e: [::core::ffi::c_int; 2];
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
