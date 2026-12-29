// Original source: source/Opt_Contraction.c.
// /**********************************************************************
//   Opt_Contraction.c:
//
//     Opt_Contraction.c is a subroutine to update the contraction
//     coefficients using the gradient of the total energy with respect
//     to the contraction coefficients for the orbital optimization method.
//
//   Log of Opt_Contraction.c:
//
//      22/Nov/2001  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Allreduce(
        sendbuf: *const ::core::ffi::c_void,
        recvbuf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        op: MPI_Op,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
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
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    fn dgetrf_(
        M: *mut INTEGER,
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        INFO: *mut INTEGER,
    );
    fn dgetri_(
        N: *mut INTEGER,
        A: *mut ::core::ffi::c_double,
        LDA: *mut INTEGER,
        IPIV: *mut INTEGER,
        WORK: *mut ::core::ffi::c_double,
        LWORK: *mut INTEGER,
        INFO: *mut INTEGER,
    );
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
pub type INTEGER = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Opt_Contraction(
    mut orbitalOpt_iter: ::core::ffi::c_int,
    mut TotalE: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_OrbOpt_Etot: *mut ::core::ffi::c_double,
    mut OrbOpt_Hessian: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut norm_deri: ::core::ffi::c_double = 0.;
    if CGlobals::ACnt_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_9999: {
            norm_deri = Atoms_Opt_Contraction_DIIS(
                orbitalOpt_iter,
                H,
                OLP,
                CDM,
                EDM,
                His_CntCoes,
                His_D_CntCoes,
            );
        }
    } else if CGlobals::ACnt_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_10002: {
            norm_deri = Species_Opt_Contraction_DIIS(
                orbitalOpt_iter,
                TotalE,
                H,
                OLP,
                CDM,
                EDM,
                His_CntCoes,
                His_D_CntCoes,
                His_CntCoes_Species,
                His_D_CntCoes_Species,
                His_OrbOpt_Etot,
                OrbOpt_Hessian,
            );
        }
    }
    return norm_deri;
}
unsafe extern "C" fn Atoms_Opt_Contraction_DIIS(
    mut orbitalOpt_iter: ::core::ffi::c_int,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut his: ::core::ffi::c_int = 0;
    let mut his1: ::core::ffi::c_int = 0;
    let mut his2: ::core::ffi::c_int = 0;
    let mut diis_dim: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut nd: [::core::ffi::c_double; 4] = [0.; 4];
    let mut x01: ::core::ffi::c_double = 0.;
    let mut x12: ::core::ffi::c_double = 0.;
    let mut x20: ::core::ffi::c_double = 0.;
    let mut y12: ::core::ffi::c_double = 0.;
    let mut y01: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut norm_deri: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut coef_OptG: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut mixing_coef: ::core::ffi::c_double = 0.;
    let mut My_A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut DIIS_coes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CntCoes0: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut D_CntCoes0: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_CntCoes_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_CntCoes_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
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
    DIIS_coes = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16257: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_21122: {
                let fresh14 = &raw mut *IA.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    My_A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16259: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_21074: {
                let fresh15 = &raw mut *My_A.offset(i as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16261: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_21026: {
                let fresh16 = &raw mut *A.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((orbitalOpt_iter + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Snd_CntCoes_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_CntCoes_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    CntCoes0 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::Matomnum + CGlobals::MatomnumF + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_16265: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum + CGlobals::MatomnumF {
            'port_c_scope_20913: {
                let fresh17 = &raw mut *CntCoes0.offset(i as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_20915: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_20919: {
                            let fresh18 =
                                &raw mut *(*CntCoes0.offset(i as isize)).offset(j as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    D_CntCoes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_16267: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_20829: {
                let fresh19 = &raw mut *D_CntCoes.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_20831: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_20835: {
                            let fresh20 =
                                &raw mut *(*D_CntCoes.offset(i as isize)).offset(j as isize);
                            *fresh20 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    D_CntCoes0 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_16269: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_20745: {
                let fresh21 = &raw mut *D_CntCoes0.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_20747: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_20751: {
                            let fresh22 =
                                &raw mut *(*D_CntCoes0.offset(i as isize)).offset(j as isize);
                            *fresh22 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_20632: {
            PrintMemory(
                b"Opt_Contraction: CntCoes0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Opt_Contraction: D_CntCoes\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Opt_Contraction: D_CntCoes0\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    D_RCntCoes(CGlobals::CntCoes, D_CntCoes, H, OLP, CDM, EDM);
    norm_deri = NormD_RCnt(D_CntCoes);
    if CGlobals::orbitalOpt_History
        < orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int
    {
        diis_dim = CGlobals::orbitalOpt_History;
    } else {
        diis_dim = orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int;
    }
    if diis_dim < 1 as ::core::ffi::c_int {
        diis_dim = 1 as ::core::ffi::c_int;
    }
    mixing_coef = 4.0f64 * CGlobals::orbitalOpt_SD_step / norm_deri;
    if 0.05f64 < mixing_coef {
        mixing_coef = 0.05f64;
    }
    'port_c_scope_16277: {
        his = diis_dim - 1 as ::core::ffi::c_int;
        while (0 as ::core::ffi::c_int) < his {
            'port_c_scope_19239: {
                'port_c_scope_19240: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_19244: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            'port_c_scope_19247: {
                                be = 0 as ::core::ffi::c_int;
                                while be < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                    'port_c_scope_19251: {
                                        'port_c_scope_19252: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(Cwan as isize))
                                            .offset(be as isize)
                                            {
                                                'port_c_scope_19256: {
                                                    *(*(*(*His_CntCoes.offset(his as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                    .offset(p as isize) = *(*(*(*His_CntCoes
                                                        .offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                    .offset(p as isize);
                                                    *(*(*(*His_D_CntCoes.offset(his as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                    .offset(p as isize) = *(*(*(*His_D_CntCoes
                                                        .offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                    .offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                    .offset(p as isize);
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    be += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            his -= 1;
        }
    }
    'port_c_scope_16278: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_19107: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_19110: {
                    be = 0 as ::core::ffi::c_int;
                    while be < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                        'port_c_scope_19114: {
                            'port_c_scope_19115: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(Cwan as isize))
                                    .offset(be as isize)
                                {
                                    'port_c_scope_19119: {
                                        *(*(*(*His_CntCoes
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(be as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes
                                            .offset(Mc_AN as isize))
                                        .offset(be as isize))
                                        .offset(p as isize);
                                        *(*(*(*His_D_CntCoes
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(be as isize))
                                        .offset(p as isize) = *(*(*D_CntCoes
                                            .offset(Mc_AN as isize))
                                        .offset(be as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        be += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if diis_dim == 1 as ::core::ffi::c_int {
        'port_c_scope_17745: {
            'port_c_scope_18999: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_19003: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        'port_c_scope_19006: {
                            be = 0 as ::core::ffi::c_int;
                            while be < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                'port_c_scope_19010: {
                                    'port_c_scope_19011: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(Cwan as isize))
                                        .offset(be as isize)
                                        {
                                            'port_c_scope_19015: {
                                                *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                .offset(p as isize) -= mixing_coef
                                                    * *(*(*D_CntCoes.offset(Mc_AN as isize))
                                                        .offset(be as isize))
                                                    .offset(p as isize);
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                be += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    } else {
        'port_c_scope_17746: {
            'port_c_scope_17747: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_18851: {
                        'port_c_scope_18852: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 < diis_dim {
                                'port_c_scope_18856: {
                                    sum = 0.0f64;
                                    'port_c_scope_18858: {
                                        Mc_AN = 1 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_18875: {
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                'port_c_scope_18878: {
                                                    be = 0 as ::core::ffi::c_int;
                                                    while be
                                                        < *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize)
                                                    {
                                                        'port_c_scope_18882: {
                                                            'port_c_scope_18883: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(Cwan as isize))
                                                                .offset(be as isize)
                                                                {
                                                                    'port_c_scope_18887: {
                                                                        sum
                                                                            += *(*(*(*His_D_CntCoes.offset(his1 as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(be as isize))
                                                                                .offset(p as isize)
                                                                                * *(*(*(*His_D_CntCoes.offset(his2 as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(be as isize))
                                                                                    .offset(p as isize);
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        be += 1;
                                                    }
                                                }
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                    *(*My_A.offset(his1 as isize)).offset(his2 as isize) = sum;
                                }
                                his2 += 1;
                            }
                        }
                    }
                    his1 += 1;
                }
            }
            'port_c_scope_17748: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_18760: {
                        'port_c_scope_18761: {
                            his2 = his1;
                            while his2 < diis_dim {
                                'port_c_scope_18765: {
                                    MPI_Allreduce(
                                        (*My_A.offset(his1 as isize)).offset(his2 as isize)
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        (*A.offset(his1 as isize)).offset(his2 as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        1 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        &raw mut CGlobals::ompi_mpi_op_sum
                                            as *mut ::core::ffi::c_void
                                            as MPI_Op,
                                        CGlobals::mpi_comm_level1,
                                    );
                                    *(*A.offset(his2 as isize)).offset(his1 as isize) =
                                        *(*A.offset(his1 as isize)).offset(his2 as isize);
                                }
                                his2 += 1;
                            }
                        }
                    }
                    his1 += 1;
                }
            }
            'port_c_scope_17749: {
                his1 = 1 as ::core::ffi::c_int;
                while his1 <= diis_dim {
                    'port_c_scope_18720: {
                        *(*A.offset((his1 - 1 as ::core::ffi::c_int) as isize))
                            .offset(diis_dim as isize) = 1.0f64;
                        *(*A.offset(diis_dim as isize))
                            .offset((his1 - 1 as ::core::ffi::c_int) as isize) = 1.0f64;
                    }
                    his1 += 1;
                }
            }
            *(*A.offset(diis_dim as isize)).offset(diis_dim as isize) = 0.0f64;
            Inverse(diis_dim, A, IA);
            'port_c_scope_17752: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_17983: {
                        *DIIS_coes.offset(his1 as isize) =
                            *(*IA.offset(his1 as isize)).offset(diis_dim as isize);
                    }
                    his1 += 1;
                }
            }
            if 1.0e-2f64 < norm_deri {
                coef_OptG = 0.1f64;
            } else if 1.0e-3f64 < norm_deri {
                coef_OptG = 0.2f64;
            } else if 1.0e-4f64 < norm_deri {
                coef_OptG = 0.4f64;
            } else if 1.0e-5f64 < norm_deri {
                coef_OptG = 0.5f64;
            } else {
                coef_OptG = 0.7f64;
            }
            'port_c_scope_17754: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_17758: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        'port_c_scope_17761: {
                            be = 0 as ::core::ffi::c_int;
                            while be < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                'port_c_scope_17765: {
                                    'port_c_scope_17766: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(Cwan as isize))
                                        .offset(be as isize)
                                        {
                                            'port_c_scope_17770: {
                                                sum1 = 0.0f64;
                                                'port_c_scope_17772: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_17849: {
                                                            sum1 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_CntCoes
                                                                    .offset(his1 as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(be as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                sum2 = 0.0f64;
                                                'port_c_scope_17774: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_17804: {
                                                            sum2 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_D_CntCoes
                                                                    .offset(his1 as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(be as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                    .offset(be as isize))
                                                .offset(p as isize) = sum1 - coef_OptG * sum2;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                be += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize] = norm_deri;
    if myid == Host_ID {
        printf(
            b"<Opt_Contraction> Norm of derivatives = %15.12f \n\0" as *const u8
                as *const ::core::ffi::c_char,
            norm_deri,
        );
    }
    'port_c_scope_16282: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17473: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_17476: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                        'port_c_scope_17480: {
                            sum = 0.0f64;
                            'port_c_scope_17482: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(Cwan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_17552: {
                                        p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                            .offset(Cwan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        'port_c_scope_17554: {
                                            q = 0 as ::core::ffi::c_int;
                                            while q < *(*CGlobals::Spe_Specified_Num
                                                .offset(Cwan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_17558: {
                                                    q0 = *(*(*CGlobals::Spe_Trans_Orbital
                                                        .offset(Cwan as isize))
                                                    .offset(al as isize))
                                                    .offset(q as isize);
                                                    tmp0 = *(*(*CGlobals::CntCoes
                                                        .offset(Mc_AN as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize)
                                                        * *(*(*CGlobals::CntCoes
                                                            .offset(Mc_AN as isize))
                                                        .offset(al as isize))
                                                        .offset(q as isize);
                                                    sum += tmp0
                                                        * *(*(*(*(*OLP.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(Mc_AN as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(p0 as isize))
                                                        .offset(q0 as isize);
                                                }
                                                q += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            tmp0 = 1.0f64 / sqrt(sum);
                            'port_c_scope_17484: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(Cwan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_17488: {
                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes
                                            .offset(Mc_AN as isize))
                                        .offset(al as isize))
                                        .offset(p as isize)
                                            * tmp0;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_17361: {
            printf(
                b"<Opt_Contraction> Contraction coefficients\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_17363: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_17367: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        'port_c_scope_17370: {
                            be = 0 as ::core::ffi::c_int;
                            while be < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                                'port_c_scope_17374: {
                                    'port_c_scope_17375: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(Cwan as isize))
                                        .offset(be as isize)
                                        {
                                            'port_c_scope_17379: {
                                                printf(
                                                    b"  Mc_AN=%2d Gc_AN=%2d be=%2d p=%2d  %15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    Mc_AN,
                                                    Gc_AN,
                                                    be,
                                                    p,
                                                    *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(be as isize))
                                                        .offset(p as isize),
                                                );
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                be += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    'port_c_scope_16284: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_17092: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_17097: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_17186: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_17197: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_17233: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_17237: {
                                                be = 0 as ::core::ffi::c_int;
                                                while be
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_17241: {
                                                        size1 += *(*CGlobals::Spe_Specified_Num
                                                            .offset(wan as isize))
                                                        .offset(be as isize);
                                                    }
                                                    be += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                *Snd_CntCoes_Size.offset(IDS as isize) = size1;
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
                            'port_c_scope_17187: {
                                *Snd_CntCoes_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_17136: {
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
                                *Rcv_CntCoes_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_17137: {
                                *Rcv_CntCoes_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_17098: {
                        *Snd_CntCoes_Size.offset(myid as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_CntCoes_Size.offset(myid as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_16286: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_16630: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_16635: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_16869: {
                                size1 = *Snd_CntCoes_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_16873: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_16906: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_16910: {
                                                be = 0 as ::core::ffi::c_int;
                                                while be
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_16914: {
                                                        'port_c_scope_16915: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(be as isize)
                                                            {
                                                                'port_c_scope_16919: {
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(be as isize))
                                                                        .offset(p as isize);
                                                                    num += 1;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    be += 1;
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
                            'port_c_scope_16670: {
                                size2 = *Rcv_CntCoes_Size.offset(IDR as isize);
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
                                'port_c_scope_16676: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize) {
                                        'port_c_scope_16688: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_16692: {
                                                be = 0 as ::core::ffi::c_int;
                                                while be
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_16696: {
                                                        'port_c_scope_16697: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(be as isize)
                                                            {
                                                                'port_c_scope_16701: {
                                                                    *(*(*CGlobals::CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(be as isize))
                                                                    .offset(p as isize) =
                                                                        *tmp_array2
                                                                            .offset(num as isize);
                                                                    num += 1;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    be += 1;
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
                            'port_c_scope_16640: {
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
    free(Snd_CntCoes_Size as *mut ::core::ffi::c_void);
    free(Rcv_CntCoes_Size as *mut ::core::ffi::c_void);
    'port_c_scope_16289: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum + CGlobals::MatomnumF {
            'port_c_scope_16558: {
                'port_c_scope_16559: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16574: {
                            free(*(*CntCoes0.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CntCoes0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CntCoes0 as *mut ::core::ffi::c_void);
    'port_c_scope_16291: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_16497: {
                'port_c_scope_16498: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16513: {
                            free(*(*D_CntCoes.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D_CntCoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D_CntCoes as *mut ::core::ffi::c_void);
    'port_c_scope_16293: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_16435: {
                'port_c_scope_16436: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16451: {
                            free(*(*D_CntCoes0.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D_CntCoes0.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D_CntCoes0 as *mut ::core::ffi::c_void);
    'port_c_scope_16295: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_16402: {
                free(*My_A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(My_A as *mut ::core::ffi::c_void);
    'port_c_scope_16297: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_16369: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_16299: {
        i = 0 as ::core::ffi::c_int;
        while i < orbitalOpt_iter + 2 as ::core::ffi::c_int {
            'port_c_scope_16335: {
                free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(IA as *mut ::core::ffi::c_void);
    free(DIIS_coes as *mut ::core::ffi::c_void);
    if firsttime != 0 {
        'port_c_scope_16310: {
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    return CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize];
}
unsafe extern "C" fn Species_Opt_Contraction_DIIS(
    mut orbitalOpt_iter: ::core::ffi::c_int,
    mut TotalE: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_OrbOpt_Etot: *mut ::core::ffi::c_double,
    mut OrbOpt_Hessian: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut his: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut my_po: ::core::ffi::c_int = 0;
    let mut his1: ::core::ffi::c_int = 0;
    let mut his2: ::core::ffi::c_int = 0;
    let mut diis_dim: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut dim_H: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut al1: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut al2: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut nd: [::core::ffi::c_double; 4] = [0.; 4];
    let mut x01: ::core::ffi::c_double = 0.;
    let mut x12: ::core::ffi::c_double = 0.;
    let mut x20: ::core::ffi::c_double = 0.;
    let mut y12: ::core::ffi::c_double = 0.;
    let mut y01: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut c0: ::core::ffi::c_double = 0.;
    let mut c1: ::core::ffi::c_double = 0.;
    let mut MinKo: ::core::ffi::c_double = 0.;
    let mut MaxStep: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut norm_deri: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut coef_OptG: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut mixing_coef: ::core::ffi::c_double = 0.;
    let mut My_A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DIIS_coes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut DCntCoes_Spe: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut OLPtmp: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut TmpVec1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpVec2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut U: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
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
    DIIS_coes = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10074: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_16103: {
                let fresh0 = &raw mut *IA.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    My_A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10076: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_16055: {
                let fresh1 = &raw mut *My_A.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10078: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_16007: {
                let fresh2 = &raw mut *A.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    D_CntCoes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10081: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_15909: {
                let fresh3 = &raw mut *D_CntCoes.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15911: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15915: {
                            let fresh4 =
                                &raw mut *(*D_CntCoes.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    DCntCoes_Spe = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10083: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_15825: {
                let fresh5 = &raw mut *DCntCoes_Spe.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15827: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15831: {
                            let fresh6 =
                                &raw mut *(*DCntCoes_Spe.offset(i as isize)).offset(j as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    OLPtmp = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10085: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_15741: {
                let fresh7 = &raw mut *OLPtmp.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15743: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15747: {
                            let fresh8 = &raw mut *(*OLPtmp.offset(i as isize)).offset(j as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_15697: {
            PrintMemory(
                b"Opt_Contraction: D_CntCoes\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    dim_H = 0 as ::core::ffi::c_int;
    'port_c_scope_10088: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_15643: {
                'port_c_scope_15644: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_15648: {
                            'port_c_scope_15649: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_15653: {
                                        dim_H += 1;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    if orbitalOpt_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_15586: {
            'port_c_scope_15587: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_15591: {
                        'port_c_scope_15592: {
                            j = 0 as ::core::ffi::c_int;
                            while j < dim_H {
                                'port_c_scope_15608: {
                                    *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize) =
                                        0.0f64;
                                }
                                j += 1;
                            }
                        }
                        *(*OrbOpt_Hessian.offset(i as isize)).offset(i as isize) = 1.0f64;
                    }
                    i += 1;
                }
            }
        }
    }
    TmpVec1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    TmpVec2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    U = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10093: {
        i = 0 as ::core::ffi::c_int;
        while i < dim_H + 5 as ::core::ffi::c_int {
            'port_c_scope_15512: {
                let fresh9 = &raw mut *U.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10095: {
        let mut p: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wan: ::core::ffi::c_int = 0;
        let mut al: ::core::ffi::c_int = 0;
        'port_c_scope_15386: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_15390: {
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_15395: {
                            'port_c_scope_15396: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_15400: {
                                        'port_c_scope_15401: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_15405: {
                                                    printf(
                                                        b"E Init_CntCoes Mc_AN=%2d Gc_AN=%2d al=%2d p=%2d  %15.12f\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        Mc_AN,
                                                        Gc_AN,
                                                        al,
                                                        p,
                                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize),
                                                    );
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    al += 1;
                                }
                            }
                        }
                    }
                }
                Mc_AN += 1;
            }
        }
    }
    D_ACntCoes(CGlobals::CntCoes, D_CntCoes, DCntCoes_Spe, H, OLP, CDM, EDM);
    norm_deri = NormD_ACnt(DCntCoes_Spe);
    if CGlobals::orbitalOpt_History
        < orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int
    {
        diis_dim = CGlobals::orbitalOpt_History;
    } else {
        diis_dim = orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int;
    }
    if diis_dim < 1 as ::core::ffi::c_int {
        diis_dim = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_10100: {
        his = diis_dim - 1 as ::core::ffi::c_int;
        while (0 as ::core::ffi::c_int) < his {
            'port_c_scope_13527: {
                'port_c_scope_13528: {
                    wan = 0 as ::core::ffi::c_int;
                    while wan < CGlobals::SpeciesNum {
                        'port_c_scope_13548: {
                            'port_c_scope_13549: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_13553: {
                                        'port_c_scope_13554: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_13558: {
                                                    *(*(*(*His_CntCoes_Species
                                                        .offset(his as isize))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) =
                                                        *(*(*(*His_CntCoes_Species.offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize);
                                                    *(*(*(*His_D_CntCoes_Species
                                                        .offset(his as isize))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) =
                                                        *(*(*(*His_D_CntCoes_Species.offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize);
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    al += 1;
                                }
                            }
                        }
                        wan += 1;
                    }
                }
                *His_OrbOpt_Etot.offset(his as isize) =
                    *His_OrbOpt_Etot.offset((his - 1 as ::core::ffi::c_int) as isize);
            }
            his -= 1;
        }
    }
    'port_c_scope_10101: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_13413: {
                'port_c_scope_13414: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_13418: {
                            'port_c_scope_13419: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_13423: {
                                        *(*(*(*His_CntCoes_Species
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        *(*(*(*His_D_CntCoes_Species
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize) = *(*(*DCntCoes_Spe
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    *His_OrbOpt_Etot.offset(0 as ::core::ffi::c_int as isize) = TotalE;
    if diis_dim == 1 as ::core::ffi::c_int {
        'port_c_scope_11222: {
            MaxStep = 0.0f64;
            'port_c_scope_13213: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_13309: {
                        'port_c_scope_13310: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_13314: {
                                    'port_c_scope_13315: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_13319: {
                                                if MaxStep
                                                    < fabs(
                                                        *(*(*DCntCoes_Spe.offset(wan as isize))
                                                            .offset(al as isize))
                                                        .offset(p as isize),
                                                    )
                                                {
                                                    MaxStep = fabs(
                                                        *(*(*DCntCoes_Spe.offset(wan as isize))
                                                            .offset(al as isize))
                                                        .offset(p as isize),
                                                    );
                                                }
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            mixing_coef = CGlobals::orbitalOpt_SD_step / MaxStep;
            'port_c_scope_13215: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_13219: {
                        'port_c_scope_13220: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_13224: {
                                    'port_c_scope_13225: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_13229: {
                                                *(*(*CGlobals::CntCoes_Species
                                                    .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize) -= mixing_coef
                                                    * *(*(*DCntCoes_Spe.offset(wan as isize))
                                                        .offset(al as isize))
                                                    .offset(p as isize);
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
        }
    } else {
        'port_c_scope_11223: {
            'port_c_scope_11224: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_13068: {
                        'port_c_scope_13069: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 < diis_dim {
                                'port_c_scope_13073: {
                                    sum = 0.0f64;
                                    'port_c_scope_13075: {
                                        wan = 0 as ::core::ffi::c_int;
                                        while wan < CGlobals::SpeciesNum {
                                            'port_c_scope_13106: {
                                                'port_c_scope_13107: {
                                                    al = 0 as ::core::ffi::c_int;
                                                    while al
                                                        < *CGlobals::Spe_Total_CNO
                                                            .offset(wan as isize)
                                                    {
                                                        'port_c_scope_13111: {
                                                            'port_c_scope_13112: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al as isize)
                                                                {
                                                                    'port_c_scope_13116: {
                                                                        sum
                                                                            += *(*(*(*His_D_CntCoes_Species.offset(his1 as isize))
                                                                                .offset(wan as isize))
                                                                                .offset(al as isize))
                                                                                .offset(p as isize)
                                                                                * *(*(*(*His_D_CntCoes_Species.offset(his2 as isize))
                                                                                    .offset(wan as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize);
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        al += 1;
                                                    }
                                                }
                                            }
                                            wan += 1;
                                        }
                                    }
                                    *(*A.offset(his1 as isize)).offset(his2 as isize) = sum;
                                    if his1 == his2 {
                                        *B.offset(his1 as isize) = 0.0f64;
                                    }
                                }
                                his2 += 1;
                            }
                        }
                    }
                    his1 += 1;
                }
            }
            *B.offset(diis_dim as isize) = 1.0f64;
            'port_c_scope_11226: {
                his1 = 1 as ::core::ffi::c_int;
                while his1 <= diis_dim {
                    'port_c_scope_13021: {
                        *(*A.offset((his1 - 1 as ::core::ffi::c_int) as isize))
                            .offset(diis_dim as isize) = 1.0f64;
                        *(*A.offset(diis_dim as isize))
                            .offset((his1 - 1 as ::core::ffi::c_int) as isize) = 1.0f64;
                    }
                    his1 += 1;
                }
            }
            *(*A.offset(diis_dim as isize)).offset(diis_dim as isize) = 0.0f64;
            Inverse_Mat(diis_dim, A, IA);
            'port_c_scope_11229: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_12640: {
                        sum = 0.0f64;
                        'port_c_scope_12642: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 <= diis_dim {
                                'port_c_scope_12655: {
                                    sum += *(*IA.offset(his1 as isize)).offset(his2 as isize)
                                        * *B.offset(his2 as isize);
                                }
                                his2 += 1;
                            }
                        }
                        *DIIS_coes.offset(his1 as isize) = sum;
                    }
                    his1 += 1;
                }
            }
            'port_c_scope_11230: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_12462: {
                        'port_c_scope_12463: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_12467: {
                                    'port_c_scope_12468: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_12472: {
                                                sum1 = 0.0f64;
                                                'port_c_scope_12474: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_12561: {
                                                            sum1 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_CntCoes_Species
                                                                    .offset(his1 as isize))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                sum2 = 0.0f64;
                                                'port_c_scope_12476: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_12516: {
                                                            sum2 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_D_CntCoes_Species
                                                                    .offset(his1 as isize))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                *(*(*CGlobals::CntCoes_Species
                                                    .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize) = sum1;
                                                *(*(*DCntCoes_Spe.offset(wan as isize))
                                                    .offset(al as isize))
                                                .offset(p as isize) = sum2;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            'port_c_scope_11231: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_12324: {
                        j = 0 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_12327: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_12340: {
                                    'port_c_scope_12341: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_12345: {
                                                'port_c_scope_12346: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_12350: {
                                                            d = *(*(*(*His_CntCoes_Species
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize)
                                                                - *(*(*(*His_CntCoes_Species
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                            sum += *(*OrbOpt_Hessian
                                                                .offset(i as isize))
                                                            .offset(j as isize)
                                                                * d;
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *TmpVec1.offset(i as isize) = sum;
                    }
                    i += 1;
                }
            }
            tmp1 = 0.0f64;
            tmp2 = 0.0f64;
            i = 0 as ::core::ffi::c_int;
            'port_c_scope_11235: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_12166: {
                        'port_c_scope_12167: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_12171: {
                                    'port_c_scope_12172: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_12176: {
                                                d1 = *(*(*(*His_D_CntCoes_Species
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize)
                                                    - *(*(*(*His_D_CntCoes_Species.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize);
                                                d2 = *(*(*(*His_CntCoes_Species
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize)
                                                    - *(*(*(*His_CntCoes_Species.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize);
                                                tmp1 += d1 * d2;
                                                tmp2 += d2 * *TmpVec1.offset(i as isize);
                                                i += 1;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            c0 = 1.0f64 / tmp1;
            c1 = 1.0f64 / tmp2;
            if 0.0f64 < c0 {
                'port_c_scope_11907: {
                    i = 0 as ::core::ffi::c_int;
                    'port_c_scope_11909: {
                        wan1 = 0 as ::core::ffi::c_int;
                        while wan1 < CGlobals::SpeciesNum {
                            'port_c_scope_11913: {
                                'port_c_scope_11914: {
                                    al1 = 0 as ::core::ffi::c_int;
                                    while al1 < *CGlobals::Spe_Total_CNO.offset(wan1 as isize) {
                                        'port_c_scope_11918: {
                                            'port_c_scope_11919: {
                                                p1 = 0 as ::core::ffi::c_int;
                                                while p1
                                                    < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan1 as isize))
                                                    .offset(al1 as isize)
                                                {
                                                    'port_c_scope_11923: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_11925: {
                                                            wan2 = 0 as ::core::ffi::c_int;
                                                            while wan2 < CGlobals::SpeciesNum {
                                                                'port_c_scope_11932: {
                                                                    'port_c_scope_11933: {
                                                                        al2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while al2
                                                                            < *CGlobals::Spe_Total_CNO.offset(
                                                                                wan2 as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_11937: {
                                                                                'port_c_scope_11938: {
                                                                                    p2 = 0 as ::core::ffi::c_int;
                                                                                    while p2
                                                                                        < *(*CGlobals::Spe_Specified_Num.offset(wan2 as isize))
                                                                                            .offset(al2 as isize)
                                                                                    {
                                                                                        'port_c_scope_11942: {
                                                                                            d1 = *(*(*(*His_D_CntCoes_Species
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(wan1 as isize))
                                                                                                .offset(al1 as isize))
                                                                                                .offset(p1 as isize)
                                                                                                - *(*(*(*His_D_CntCoes_Species
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(wan1 as isize))
                                                                                                    .offset(al1 as isize))
                                                                                                    .offset(p1 as isize);
                                                                                            d2 = *(*(*(*His_D_CntCoes_Species
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(wan2 as isize))
                                                                                                .offset(al2 as isize))
                                                                                                .offset(p2 as isize)
                                                                                                - *(*(*(*His_D_CntCoes_Species
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(wan2 as isize))
                                                                                                    .offset(al2 as isize))
                                                                                                    .offset(p2 as isize);
                                                                                            *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize)
                                                                                                += c0 * d1 * d2
                                                                                                    - c1 * *TmpVec1.offset(i as isize)
                                                                                                        * *TmpVec1.offset(j as isize);
                                                                                            j += 1;
                                                                                        }
                                                                                        p2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            al2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                wan2 += 1;
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                    p1 += 1;
                                                }
                                            }
                                        }
                                        al1 += 1;
                                    }
                                }
                            }
                            wan1 += 1;
                        }
                    }
                }
            }
            'port_c_scope_11239: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_11859: {
                        'port_c_scope_11860: {
                            j = 0 as ::core::ffi::c_int;
                            while j < dim_H {
                                'port_c_scope_11864: {
                                    *(*U.offset((i + 1 as ::core::ffi::c_int) as isize))
                                        .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                        *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            Eigen_lapack(U, ko, dim_H, dim_H);
            MinKo = 0.1f64;
            'port_c_scope_11242: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_11801: {
                        if *ko.offset((i + 1 as ::core::ffi::c_int) as isize) < MinKo {
                            *ko.offset((i + 1 as ::core::ffi::c_int) as isize) = MinKo;
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_11243: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_11683: {
                        j = 1 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_11686: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_11704: {
                                    'port_c_scope_11705: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_11709: {
                                                'port_c_scope_11710: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_11714: {
                                                            sum += *(*U.offset(j as isize)).offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) * *(*(*DCntCoes_Spe
                                                                .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize);
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *(*U.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(0 as ::core::ffi::c_int as isize) = sum;
                    }
                    i += 1;
                }
            }
            'port_c_scope_11244: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_11563: {
                        j = 1 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_11566: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_11584: {
                                    'port_c_scope_11585: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_11589: {
                                                'port_c_scope_11590: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_11594: {
                                                            sum += *(*U.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(j as isize)
                                                                * *(*U.offset(j as isize)).offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                / *ko.offset(j as isize);
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *(*U.offset(0 as ::core::ffi::c_int as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize) = sum;
                    }
                    i += 1;
                }
            }
            MaxStep = 0.0f64;
            'port_c_scope_11246: {
                i = 1 as ::core::ffi::c_int;
                while i <= dim_H {
                    'port_c_scope_11517: {
                        if MaxStep
                            < fabs(
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
                            )
                        {
                            MaxStep = fabs(
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
                            );
                        }
                    }
                    i += 1;
                }
            }
            if 0.001f64 < MaxStep {
                'port_c_scope_11472: {
                    'port_c_scope_11473: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= dim_H {
                            'port_c_scope_11477: {
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                    0.001f64
                                        * *(*U.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize)
                                        / MaxStep;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::OrbOpt_OptMethod == 2 as ::core::ffi::c_int {
                'port_c_scope_11250: {
                    i = 1 as ::core::ffi::c_int;
                    'port_c_scope_11387: {
                        wan = 0 as ::core::ffi::c_int;
                        while wan < CGlobals::SpeciesNum {
                            'port_c_scope_11391: {
                                'port_c_scope_11392: {
                                    al = 0 as ::core::ffi::c_int;
                                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                        'port_c_scope_11396: {
                                            'port_c_scope_11397: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_11401: {
                                                        *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize) -= *(*U.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(i as isize);
                                                        i += 1;
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        al += 1;
                                    }
                                }
                            }
                            wan += 1;
                        }
                    }
                }
            } else if CGlobals::OrbOpt_OptMethod == 1 as ::core::ffi::c_int {
                'port_c_scope_11253: {
                    if 1.0e-2f64 < norm_deri {
                        coef_OptG = 0.05f64;
                    } else if 1.0e-3f64 < norm_deri {
                        coef_OptG = 0.10f64;
                    } else if 1.0e-4f64 < norm_deri {
                        coef_OptG = 0.15f64;
                    } else if 1.0e-5f64 < norm_deri {
                        coef_OptG = 0.20f64;
                    } else if 1.0e-6f64 < norm_deri {
                        coef_OptG = 0.40f64;
                    }
                    'port_c_scope_11255: {
                        wan = 0 as ::core::ffi::c_int;
                        while wan < CGlobals::SpeciesNum {
                            'port_c_scope_11259: {
                                'port_c_scope_11260: {
                                    al = 0 as ::core::ffi::c_int;
                                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                        'port_c_scope_11264: {
                                            'port_c_scope_11265: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_11269: {
                                                        *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize) -= coef_OptG
                                                            * *(*(*DCntCoes_Spe
                                                                .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize);
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        al += 1;
                                    }
                                }
                            }
                            wan += 1;
                        }
                    }
                }
            }
        }
    }
    CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize] = norm_deri;
    if myid == Host_ID {
        printf(
            b"<Opt_Contraction> Norm of derivatives = %15.12f \n\0" as *const u8
                as *const ::core::ffi::c_char,
            norm_deri,
        );
    }
    'port_c_scope_10106: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_10945: {
                Mc_AN = 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                while po == 0 as ::core::ffi::c_int && Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_11137: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        if wan == Cwan {
                            'port_c_scope_11145: {
                                po = 1 as ::core::ffi::c_int;
                                Mc_AN1 = Mc_AN;
                            }
                        }
                        Mc_AN += 1;
                    }
                }
                my_po = po * (myid + 1 as ::core::ffi::c_int);
                MPI_Allreduce(
                    &raw mut my_po as *const ::core::ffi::c_void,
                    &raw mut po as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                ID = po - 1 as ::core::ffi::c_int;
                if myid == ID {
                    'port_c_scope_11011: {
                        'port_c_scope_11012: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                                'port_c_scope_11016: {
                                    'port_c_scope_11017: {
                                        be = 0 as ::core::ffi::c_int;
                                        while be < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                                            'port_c_scope_11021: {
                                                *(*(*OLPtmp.offset(wan as isize))
                                                    .offset(al as isize))
                                                .offset(be as isize) = *(*(*(*(*OLP
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN1 as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(al as isize))
                                                .offset(be as isize);
                                            }
                                            be += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                }
                'port_c_scope_10953: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                        'port_c_scope_10957: {
                            MPI_Bcast(
                                (*(*OLPtmp.offset(wan as isize)).offset(al as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                *CGlobals::Spe_Total_NO.offset(wan as isize),
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    'port_c_scope_10107: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_10715: {
                'port_c_scope_10716: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_10720: {
                            sum = 0.0f64;
                            'port_c_scope_10722: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_10792: {
                                        p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        'port_c_scope_10794: {
                                            q = 0 as ::core::ffi::c_int;
                                            while q < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_10798: {
                                                    q0 = *(*(*CGlobals::Spe_Trans_Orbital
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(q as isize);
                                                    tmp0 = *(*(*CGlobals::CntCoes_Species
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize)
                                                        * *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(q as isize);
                                                    sum += tmp0
                                                        * *(*(*OLPtmp.offset(wan as isize))
                                                            .offset(p0 as isize))
                                                        .offset(q0 as isize);
                                                }
                                                q += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            tmp0 = 1.0f64 / sqrt(sum);
                            'port_c_scope_10724: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_10728: {
                                        *(*(*CGlobals::CntCoes_Species.offset(wan as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize)
                                            * tmp0;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_10608: {
            printf(
                b"<Opt_Contraction> Contraction coefficients\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            'port_c_scope_10611: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_10615: {
                        'port_c_scope_10616: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_10620: {
                                    'port_c_scope_10621: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_10625: {
                                                printf(
                                                    b"  wan=%2d al=%2d p=%2d  %15.12f\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    wan,
                                                    al,
                                                    p,
                                                    *(*(*CGlobals::CntCoes_Species
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize),
                                                );
                                                fflush(CGlobals::stdout);
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
        }
    }
    'port_c_scope_10109: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
            'port_c_scope_10503: {
                Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_10506: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_10510: {
                            'port_c_scope_10511: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_10515: {
                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_10111: {
        i = 0 as ::core::ffi::c_int;
        while i < dim_H + 5 as ::core::ffi::c_int {
            'port_c_scope_10469: {
                free(*U.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(U as *mut ::core::ffi::c_void);
    free(TmpVec1 as *mut ::core::ffi::c_void);
    free(TmpVec2 as *mut ::core::ffi::c_void);
    'port_c_scope_10115: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_10394: {
                'port_c_scope_10395: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_10410: {
                            free(*(*OLPtmp.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*OLPtmp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(OLPtmp as *mut ::core::ffi::c_void);
    'port_c_scope_10117: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_10332: {
                'port_c_scope_10333: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_10348: {
                            free(*(*D_CntCoes.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D_CntCoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D_CntCoes as *mut ::core::ffi::c_void);
    'port_c_scope_10119: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_10270: {
                'port_c_scope_10271: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_10286: {
                            free(*(*DCntCoes_Spe.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*DCntCoes_Spe.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(DCntCoes_Spe as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    'port_c_scope_10122: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_10230: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_10124: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_10197: {
                free(*My_A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(My_A as *mut ::core::ffi::c_void);
    'port_c_scope_10126: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_10163: {
                free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(IA as *mut ::core::ffi::c_void);
    free(DIIS_coes as *mut ::core::ffi::c_void);
    if firsttime != 0 {
        'port_c_scope_10137: {
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    return CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize];
}
unsafe extern "C" fn Species_Opt_Contraction_EDIIS(
    mut orbitalOpt_iter: ::core::ffi::c_int,
    mut TotalE: ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_D_CntCoes_Species: *mut *mut *mut *mut ::core::ffi::c_double,
    mut His_OrbOpt_Etot: *mut ::core::ffi::c_double,
    mut OrbOpt_Hessian: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut his: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut my_po: ::core::ffi::c_int = 0;
    let mut his1: ::core::ffi::c_int = 0;
    let mut his2: ::core::ffi::c_int = 0;
    let mut diis_dim: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut dim_H: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut al1: ::core::ffi::c_int = 0;
    let mut p1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut al2: ::core::ffi::c_int = 0;
    let mut p2: ::core::ffi::c_int = 0;
    let mut nd: [::core::ffi::c_double; 4] = [0.; 4];
    let mut x01: ::core::ffi::c_double = 0.;
    let mut x12: ::core::ffi::c_double = 0.;
    let mut x20: ::core::ffi::c_double = 0.;
    let mut y12: ::core::ffi::c_double = 0.;
    let mut y01: ::core::ffi::c_double = 0.;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut c0: ::core::ffi::c_double = 0.;
    let mut c1: ::core::ffi::c_double = 0.;
    let mut MinKo: ::core::ffi::c_double = 0.;
    let mut MaxStep: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut norm_deri: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut coef_OptG: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut mixing_coef: ::core::ffi::c_double = 0.;
    let mut My_A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut IA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut DIIS_coes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut DCntCoes_Spe: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut OLPtmp: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut TmpVec1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpVec2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut U: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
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
    DIIS_coes = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    IA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_24088: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_28312: {
                let fresh26 = &raw mut *IA.offset(i as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    My_A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_24090: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_28264: {
                let fresh27 = &raw mut *My_A.offset(i as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_24092: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_28216: {
                let fresh28 = &raw mut *A.offset(i as isize);
                *fresh28 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    D_CntCoes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24095: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_28118: {
                let fresh29 = &raw mut *D_CntCoes.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_28120: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_28124: {
                            let fresh30 =
                                &raw mut *(*D_CntCoes.offset(i as isize)).offset(j as isize);
                            *fresh30 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    DCntCoes_Spe = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24097: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_28034: {
                let fresh31 = &raw mut *DCntCoes_Spe.offset(i as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_28036: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_28040: {
                            let fresh32 =
                                &raw mut *(*DCntCoes_Spe.offset(i as isize)).offset(j as isize);
                            *fresh32 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    OLPtmp = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_24099: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_27950: {
                let fresh33 = &raw mut *OLPtmp.offset(i as isize);
                *fresh33 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_27952: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_27956: {
                            let fresh34 = &raw mut *(*OLPtmp.offset(i as isize)).offset(j as isize);
                            *fresh34 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_27907: {
            PrintMemory(
                b"Opt_Contraction: D_CntCoes\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    dim_H = 0 as ::core::ffi::c_int;
    'port_c_scope_24102: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_27853: {
                'port_c_scope_27854: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_27858: {
                            'port_c_scope_27859: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_27863: {
                                        dim_H += 1;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    if orbitalOpt_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_27796: {
            'port_c_scope_27797: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_27801: {
                        'port_c_scope_27802: {
                            j = 0 as ::core::ffi::c_int;
                            while j < dim_H {
                                'port_c_scope_27818: {
                                    *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize) =
                                        0.0f64;
                                }
                                j += 1;
                            }
                        }
                        *(*OrbOpt_Hessian.offset(i as isize)).offset(i as isize) = 1.0f64;
                    }
                    i += 1;
                }
            }
        }
    }
    TmpVec1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    TmpVec2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    U = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_24107: {
        i = 0 as ::core::ffi::c_int;
        while i < dim_H + 5 as ::core::ffi::c_int {
            'port_c_scope_27722: {
                let fresh35 = &raw mut *U.offset(i as isize);
                *fresh35 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim_H + 5 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    D_ACntCoes(CGlobals::CntCoes, D_CntCoes, DCntCoes_Spe, H, OLP, CDM, EDM);
    norm_deri = NormD_ACnt(DCntCoes_Spe);
    if CGlobals::orbitalOpt_History
        < orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int
    {
        diis_dim = CGlobals::orbitalOpt_History;
    } else {
        diis_dim = orbitalOpt_iter - CGlobals::orbitalOpt_StartPulay + 1 as ::core::ffi::c_int;
    }
    if diis_dim < 1 as ::core::ffi::c_int {
        diis_dim = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_24113: {
        his = diis_dim - 1 as ::core::ffi::c_int;
        while (0 as ::core::ffi::c_int) < his {
            'port_c_scope_27490: {
                'port_c_scope_27491: {
                    wan = 0 as ::core::ffi::c_int;
                    while wan < CGlobals::SpeciesNum {
                        'port_c_scope_27511: {
                            'port_c_scope_27512: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_27516: {
                                        'port_c_scope_27517: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_27521: {
                                                    *(*(*(*His_CntCoes_Species
                                                        .offset(his as isize))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) =
                                                        *(*(*(*His_CntCoes_Species.offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize);
                                                    *(*(*(*His_D_CntCoes_Species
                                                        .offset(his as isize))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) =
                                                        *(*(*(*His_D_CntCoes_Species.offset(
                                                            (his - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize);
                                                }
                                                p += 1;
                                            }
                                        }
                                    }
                                    al += 1;
                                }
                            }
                        }
                        wan += 1;
                    }
                }
                *His_OrbOpt_Etot.offset(his as isize) =
                    *His_OrbOpt_Etot.offset((his - 1 as ::core::ffi::c_int) as isize);
            }
            his -= 1;
        }
    }
    'port_c_scope_24114: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_27376: {
                'port_c_scope_27377: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_27381: {
                            'port_c_scope_27382: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_27386: {
                                        *(*(*(*His_CntCoes_Species
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        *(*(*(*His_D_CntCoes_Species
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize) = *(*(*DCntCoes_Spe
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    *His_OrbOpt_Etot.offset(0 as ::core::ffi::c_int as isize) = TotalE;
    if diis_dim == 1 as ::core::ffi::c_int {
        'port_c_scope_25234: {
            MaxStep = 0.0f64;
            'port_c_scope_27176: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_27272: {
                        'port_c_scope_27273: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_27277: {
                                    'port_c_scope_27278: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_27282: {
                                                if MaxStep
                                                    < fabs(
                                                        *(*(*DCntCoes_Spe.offset(wan as isize))
                                                            .offset(al as isize))
                                                        .offset(p as isize),
                                                    )
                                                {
                                                    MaxStep = fabs(
                                                        *(*(*DCntCoes_Spe.offset(wan as isize))
                                                            .offset(al as isize))
                                                        .offset(p as isize),
                                                    );
                                                }
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            mixing_coef = CGlobals::orbitalOpt_SD_step / MaxStep;
            'port_c_scope_27178: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_27182: {
                        'port_c_scope_27183: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_27187: {
                                    'port_c_scope_27188: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_27192: {
                                                *(*(*CGlobals::CntCoes_Species
                                                    .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize) -= mixing_coef
                                                    * *(*(*DCntCoes_Spe.offset(wan as isize))
                                                        .offset(al as isize))
                                                    .offset(p as isize);
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
        }
    } else {
        'port_c_scope_25235: {
            'port_c_scope_25236: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_26890: {
                        'port_c_scope_26891: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 < diis_dim {
                                'port_c_scope_26895: {
                                    sum1 = 0.0f64;
                                    sum2 = 0.0f64;
                                    'port_c_scope_26898: {
                                        wan = 0 as ::core::ffi::c_int;
                                        while wan < CGlobals::SpeciesNum {
                                            'port_c_scope_26946: {
                                                'port_c_scope_26947: {
                                                    al = 0 as ::core::ffi::c_int;
                                                    while al
                                                        < *CGlobals::Spe_Total_CNO
                                                            .offset(wan as isize)
                                                    {
                                                        'port_c_scope_26951: {
                                                            'port_c_scope_26952: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al as isize)
                                                                {
                                                                    'port_c_scope_26956: {
                                                                        sum1
                                                                            += (*(*(*(*His_CntCoes_Species.offset(his1 as isize))
                                                                                .offset(wan as isize))
                                                                                .offset(al as isize))
                                                                                .offset(p as isize)
                                                                                - *(*(*(*His_CntCoes_Species.offset(his2 as isize))
                                                                                    .offset(wan as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize))
                                                                                * (*(*(*(*His_D_CntCoes_Species.offset(his1 as isize))
                                                                                    .offset(wan as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize)
                                                                                    - *(*(*(*His_D_CntCoes_Species.offset(his2 as isize))
                                                                                        .offset(wan as isize))
                                                                                        .offset(al as isize))
                                                                                        .offset(p as isize));
                                                                        sum2
                                                                            += (*(*(*(*His_CntCoes_Species.offset(his2 as isize))
                                                                                .offset(wan as isize))
                                                                                .offset(al as isize))
                                                                                .offset(p as isize)
                                                                                - *(*(*(*His_CntCoes_Species.offset(his1 as isize))
                                                                                    .offset(wan as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize))
                                                                                * (*(*(*(*His_D_CntCoes_Species.offset(his2 as isize))
                                                                                    .offset(wan as isize))
                                                                                    .offset(al as isize))
                                                                                    .offset(p as isize)
                                                                                    - *(*(*(*His_D_CntCoes_Species.offset(his1 as isize))
                                                                                        .offset(wan as isize))
                                                                                        .offset(al as isize))
                                                                                        .offset(p as isize));
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        al += 1;
                                                    }
                                                }
                                            }
                                            wan += 1;
                                        }
                                    }
                                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    *(*A.offset(his1 as isize)).offset(his2 as isize) =
                                        0.5f64 * (sum1 + sum2);
                                    if his1 == his2 {
                                        *B.offset(his1 as isize) =
                                            *His_OrbOpt_Etot.offset(his1 as isize);
                                    }
                                }
                                his2 += 1;
                            }
                        }
                    }
                    his1 += 1;
                }
            }
            *B.offset(diis_dim as isize) = 1.0f64;
            'port_c_scope_25238: {
                his1 = 1 as ::core::ffi::c_int;
                while his1 <= diis_dim {
                    'port_c_scope_26843: {
                        *(*A.offset((his1 - 1 as ::core::ffi::c_int) as isize))
                            .offset(diis_dim as isize) = 1.0f64;
                        *(*A.offset(diis_dim as isize))
                            .offset((his1 - 1 as ::core::ffi::c_int) as isize) = 1.0f64;
                    }
                    his1 += 1;
                }
            }
            *(*A.offset(diis_dim as isize)).offset(diis_dim as isize) = 0.0f64;
            printf(b"ZZZ A\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_25241: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 <= diis_dim {
                    'port_c_scope_26779: {
                        'port_c_scope_26780: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 <= diis_dim {
                                'port_c_scope_26791: {
                                    printf(
                                        b"%15.10f \0" as *const u8 as *const ::core::ffi::c_char,
                                        *(*A.offset(his1 as isize)).offset(his2 as isize),
                                    );
                                }
                                his2 += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    his1 += 1;
                }
            }
            printf(b"ZZZ B\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_25243: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 <= diis_dim {
                    'port_c_scope_26748: {
                        printf(
                            b"%15.10f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *B.offset(his1 as isize),
                        );
                    }
                    his1 += 1;
                }
            }
            Inverse_Mat(diis_dim, A, IA);
            'port_c_scope_25245: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_26680: {
                        sum = 0.0f64;
                        'port_c_scope_26682: {
                            his2 = 0 as ::core::ffi::c_int;
                            while his2 <= diis_dim {
                                'port_c_scope_26695: {
                                    sum += *(*IA.offset(his1 as isize)).offset(his2 as isize)
                                        * *B.offset(his2 as isize);
                                }
                                his2 += 1;
                            }
                        }
                        *DIIS_coes.offset(his1 as isize) = sum;
                    }
                    his1 += 1;
                }
            }
            'port_c_scope_25246: {
                his1 = 0 as ::core::ffi::c_int;
                while his1 < diis_dim {
                    'port_c_scope_26653: {
                        printf(
                            b"his1=%2d DIIS_coes[his1]=%15.10f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            his1,
                            *DIIS_coes.offset(his1 as isize),
                        );
                    }
                    his1 += 1;
                }
            }
            'port_c_scope_25247: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_26475: {
                        'port_c_scope_26476: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_26480: {
                                    'port_c_scope_26481: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_26485: {
                                                sum1 = 0.0f64;
                                                'port_c_scope_26487: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_26574: {
                                                            sum1 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_CntCoes_Species
                                                                    .offset(his1 as isize))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                sum2 = 0.0f64;
                                                'port_c_scope_26489: {
                                                    his1 = 0 as ::core::ffi::c_int;
                                                    while his1 < diis_dim {
                                                        'port_c_scope_26529: {
                                                            sum2 += *DIIS_coes
                                                                .offset(his1 as isize)
                                                                * *(*(*(*His_D_CntCoes_Species
                                                                    .offset(his1 as isize))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                        }
                                                        his1 += 1;
                                                    }
                                                }
                                                *(*(*CGlobals::CntCoes_Species
                                                    .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize) = sum1;
                                                *(*(*DCntCoes_Spe.offset(wan as isize))
                                                    .offset(al as isize))
                                                .offset(p as isize) = sum2;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            'port_c_scope_25248: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_26337: {
                        j = 0 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_26340: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_26353: {
                                    'port_c_scope_26354: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_26358: {
                                                'port_c_scope_26359: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_26363: {
                                                            d = *(*(*(*His_CntCoes_Species
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize)
                                                                - *(*(*(*His_CntCoes_Species
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(wan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize);
                                                            sum += *(*OrbOpt_Hessian
                                                                .offset(i as isize))
                                                            .offset(j as isize)
                                                                * d;
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *TmpVec1.offset(i as isize) = sum;
                    }
                    i += 1;
                }
            }
            tmp1 = 0.0f64;
            tmp2 = 0.0f64;
            i = 0 as ::core::ffi::c_int;
            'port_c_scope_25252: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_26179: {
                        'port_c_scope_26180: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_26184: {
                                    'port_c_scope_26185: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_26189: {
                                                d1 = *(*(*(*His_D_CntCoes_Species
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize)
                                                    - *(*(*(*His_D_CntCoes_Species.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize);
                                                d2 = *(*(*(*His_CntCoes_Species
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(wan as isize))
                                                .offset(al as isize))
                                                .offset(p as isize)
                                                    - *(*(*(*His_CntCoes_Species.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize);
                                                tmp1 += d1 * d2;
                                                tmp2 += d2 * *TmpVec1.offset(i as isize);
                                                i += 1;
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
            c0 = 1.0f64 / tmp1;
            c1 = 1.0f64 / tmp2;
            if 0.0f64 < c0 {
                'port_c_scope_25920: {
                    i = 0 as ::core::ffi::c_int;
                    'port_c_scope_25922: {
                        wan1 = 0 as ::core::ffi::c_int;
                        while wan1 < CGlobals::SpeciesNum {
                            'port_c_scope_25926: {
                                'port_c_scope_25927: {
                                    al1 = 0 as ::core::ffi::c_int;
                                    while al1 < *CGlobals::Spe_Total_CNO.offset(wan1 as isize) {
                                        'port_c_scope_25931: {
                                            'port_c_scope_25932: {
                                                p1 = 0 as ::core::ffi::c_int;
                                                while p1
                                                    < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan1 as isize))
                                                    .offset(al1 as isize)
                                                {
                                                    'port_c_scope_25936: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_25938: {
                                                            wan2 = 0 as ::core::ffi::c_int;
                                                            while wan2 < CGlobals::SpeciesNum {
                                                                'port_c_scope_25945: {
                                                                    'port_c_scope_25946: {
                                                                        al2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while al2
                                                                            < *CGlobals::Spe_Total_CNO.offset(
                                                                                wan2 as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_25950: {
                                                                                'port_c_scope_25951: {
                                                                                    p2 = 0 as ::core::ffi::c_int;
                                                                                    while p2
                                                                                        < *(*CGlobals::Spe_Specified_Num.offset(wan2 as isize))
                                                                                            .offset(al2 as isize)
                                                                                    {
                                                                                        'port_c_scope_25955: {
                                                                                            d1 = *(*(*(*His_D_CntCoes_Species
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(wan1 as isize))
                                                                                                .offset(al1 as isize))
                                                                                                .offset(p1 as isize)
                                                                                                - *(*(*(*His_D_CntCoes_Species
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(wan1 as isize))
                                                                                                    .offset(al1 as isize))
                                                                                                    .offset(p1 as isize);
                                                                                            d2 = *(*(*(*His_D_CntCoes_Species
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(wan2 as isize))
                                                                                                .offset(al2 as isize))
                                                                                                .offset(p2 as isize)
                                                                                                - *(*(*(*His_D_CntCoes_Species
                                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                                    .offset(wan2 as isize))
                                                                                                    .offset(al2 as isize))
                                                                                                    .offset(p2 as isize);
                                                                                            *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize)
                                                                                                += c0 * d1 * d2
                                                                                                    - c1 * *TmpVec1.offset(i as isize)
                                                                                                        * *TmpVec1.offset(j as isize);
                                                                                            j += 1;
                                                                                        }
                                                                                        p2 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            al2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                wan2 += 1;
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                    p1 += 1;
                                                }
                                            }
                                        }
                                        al1 += 1;
                                    }
                                }
                            }
                            wan1 += 1;
                        }
                    }
                }
            }
            'port_c_scope_25256: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_25872: {
                        'port_c_scope_25873: {
                            j = 0 as ::core::ffi::c_int;
                            while j < dim_H {
                                'port_c_scope_25877: {
                                    *(*U.offset((i + 1 as ::core::ffi::c_int) as isize))
                                        .offset((j + 1 as ::core::ffi::c_int) as isize) =
                                        *(*OrbOpt_Hessian.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            Eigen_lapack(U, ko, dim_H, dim_H);
            MinKo = 0.1f64;
            'port_c_scope_25259: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_25822: {
                        if *ko.offset((i + 1 as ::core::ffi::c_int) as isize) < MinKo {
                            *ko.offset((i + 1 as ::core::ffi::c_int) as isize) = MinKo;
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_25260: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_25704: {
                        j = 1 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_25707: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_25725: {
                                    'port_c_scope_25726: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_25730: {
                                                'port_c_scope_25731: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_25735: {
                                                            sum += *(*U.offset(j as isize)).offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) * *(*(*DCntCoes_Spe
                                                                .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize);
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *(*U.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(0 as ::core::ffi::c_int as isize) = sum;
                    }
                    i += 1;
                }
            }
            'port_c_scope_25261: {
                i = 0 as ::core::ffi::c_int;
                while i < dim_H {
                    'port_c_scope_25584: {
                        j = 1 as ::core::ffi::c_int;
                        sum = 0.0f64;
                        'port_c_scope_25587: {
                            wan = 0 as ::core::ffi::c_int;
                            while wan < CGlobals::SpeciesNum {
                                'port_c_scope_25605: {
                                    'port_c_scope_25606: {
                                        al = 0 as ::core::ffi::c_int;
                                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                            'port_c_scope_25610: {
                                                'port_c_scope_25611: {
                                                    p = 0 as ::core::ffi::c_int;
                                                    while p < *(*CGlobals::Spe_Specified_Num
                                                        .offset(wan as isize))
                                                    .offset(al as isize)
                                                    {
                                                        'port_c_scope_25615: {
                                                            sum += *(*U.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(j as isize)
                                                                * *(*U.offset(j as isize)).offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                / *ko.offset(j as isize);
                                                            j += 1;
                                                        }
                                                        p += 1;
                                                    }
                                                }
                                            }
                                            al += 1;
                                        }
                                    }
                                }
                                wan += 1;
                            }
                        }
                        *(*U.offset(0 as ::core::ffi::c_int as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize) = sum;
                    }
                    i += 1;
                }
            }
            MaxStep = 0.0f64;
            'port_c_scope_25263: {
                i = 1 as ::core::ffi::c_int;
                while i <= dim_H {
                    'port_c_scope_25538: {
                        if MaxStep
                            < fabs(
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
                            )
                        {
                            MaxStep = fabs(
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
                            );
                        }
                    }
                    i += 1;
                }
            }
            if 0.001f64 < MaxStep {
                'port_c_scope_25493: {
                    'port_c_scope_25494: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= dim_H {
                            'port_c_scope_25498: {
                                *(*U.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                                    0.001f64
                                        * *(*U.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize)
                                        / MaxStep;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::OrbOpt_OptMethod == 2 as ::core::ffi::c_int {
                'port_c_scope_25267: {
                    i = 1 as ::core::ffi::c_int;
                    'port_c_scope_25408: {
                        wan = 0 as ::core::ffi::c_int;
                        while wan < CGlobals::SpeciesNum {
                            'port_c_scope_25412: {
                                'port_c_scope_25413: {
                                    al = 0 as ::core::ffi::c_int;
                                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                        'port_c_scope_25417: {
                                            'port_c_scope_25418: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_25422: {
                                                        *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize) -= *(*U.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(i as isize);
                                                        i += 1;
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        al += 1;
                                    }
                                }
                            }
                            wan += 1;
                        }
                    }
                }
            } else if CGlobals::OrbOpt_OptMethod == 1 as ::core::ffi::c_int {
                'port_c_scope_25270: {
                    if 1.0e-2f64 < norm_deri {
                        coef_OptG = 0.05f64;
                    } else if 1.0e-3f64 < norm_deri {
                        coef_OptG = 0.10f64;
                    } else if 1.0e-4f64 < norm_deri {
                        coef_OptG = 0.15f64;
                    } else if 1.0e-5f64 < norm_deri {
                        coef_OptG = 0.20f64;
                    } else if 1.0e-6f64 < norm_deri {
                        coef_OptG = 0.40f64;
                    }
                    coef_OptG = 0.00f64;
                    'port_c_scope_25273: {
                        wan = 0 as ::core::ffi::c_int;
                        while wan < CGlobals::SpeciesNum {
                            'port_c_scope_25277: {
                                'port_c_scope_25278: {
                                    al = 0 as ::core::ffi::c_int;
                                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                        'port_c_scope_25282: {
                                            'port_c_scope_25283: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_25287: {
                                                        *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize) -= coef_OptG
                                                            * *(*(*DCntCoes_Spe
                                                                .offset(wan as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize);
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        al += 1;
                                    }
                                }
                            }
                            wan += 1;
                        }
                    }
                }
            }
        }
    }
    CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize] = norm_deri;
    if myid == Host_ID {
        printf(
            b"<Opt_Contraction> Norm of derivatives = %15.12f \n\0" as *const u8
                as *const ::core::ffi::c_char,
            norm_deri,
        );
    }
    'port_c_scope_24119: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_24967: {
                Mc_AN = 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_25150: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        if wan == Cwan {
                            'port_c_scope_25168: {
                                po = 1 as ::core::ffi::c_int;
                                Mc_AN1 = Mc_AN;
                            }
                        }
                        Mc_AN += 1;
                    }
                    if !(po == 0 as ::core::ffi::c_int && Mc_AN <= CGlobals::Matomnum) {
                        break;
                    }
                }
                my_po = po * (myid + 1 as ::core::ffi::c_int);
                MPI_Allreduce(
                    &raw mut my_po as *const ::core::ffi::c_void,
                    &raw mut po as *mut ::core::ffi::c_void,
                    1 as ::core::ffi::c_int,
                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                    &raw mut CGlobals::ompi_mpi_op_max as *mut ::core::ffi::c_void as MPI_Op,
                    CGlobals::mpi_comm_level1,
                );
                ID = po - 1 as ::core::ffi::c_int;
                if myid == ID {
                    'port_c_scope_25029: {
                        'port_c_scope_25030: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                                'port_c_scope_25034: {
                                    'port_c_scope_25035: {
                                        be = 0 as ::core::ffi::c_int;
                                        while be < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                                            'port_c_scope_25039: {
                                                *(*(*OLPtmp.offset(wan as isize))
                                                    .offset(al as isize))
                                                .offset(be as isize) = *(*(*(*(*OLP
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(Mc_AN1 as isize))
                                                .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(al as isize))
                                                .offset(be as isize);
                                            }
                                            be += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                }
                'port_c_scope_24975: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_NO.offset(wan as isize) {
                        'port_c_scope_24979: {
                            MPI_Bcast(
                                (*(*OLPtmp.offset(wan as isize)).offset(al as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    as *mut ::core::ffi::c_double
                                    as *mut ::core::ffi::c_void,
                                *CGlobals::Spe_Total_NO.offset(wan as isize),
                                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                    as MPI_Datatype,
                                ID,
                                CGlobals::mpi_comm_level1,
                            );
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    'port_c_scope_24120: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_24738: {
                'port_c_scope_24739: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_24743: {
                            sum = 0.0f64;
                            'port_c_scope_24745: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_24814: {
                                        p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        'port_c_scope_24816: {
                                            q = 0 as ::core::ffi::c_int;
                                            while q < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_24820: {
                                                    q0 = *(*(*CGlobals::Spe_Trans_Orbital
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(q as isize);
                                                    tmp0 = *(*(*CGlobals::CntCoes_Species
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize)
                                                        * *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(q as isize);
                                                    sum += tmp0
                                                        * *(*(*OLPtmp.offset(wan as isize))
                                                            .offset(p0 as isize))
                                                        .offset(q0 as isize);
                                                }
                                                q += 1;
                                            }
                                        }
                                    }
                                    p += 1;
                                }
                            }
                            tmp0 = 1.0f64 / sqrt(sum);
                            'port_c_scope_24747: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_24751: {
                                        *(*(*CGlobals::CntCoes_Species.offset(wan as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize)
                                            * tmp0;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_24618: {
            printf(
                b"<Opt_Contraction> Contraction coefficients and gradients\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            'port_c_scope_24621: {
                wan = 0 as ::core::ffi::c_int;
                while wan < CGlobals::SpeciesNum {
                    'port_c_scope_24625: {
                        'port_c_scope_24626: {
                            al = 0 as ::core::ffi::c_int;
                            while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                'port_c_scope_24630: {
                                    'port_c_scope_24631: {
                                        p = 0 as ::core::ffi::c_int;
                                        while p < *(*CGlobals::Spe_Specified_Num
                                            .offset(wan as isize))
                                        .offset(al as isize)
                                        {
                                            'port_c_scope_24635: {
                                                printf(
                                                    b"  wan=%2d al=%2d p=%2d  %15.12f %15.12f\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    wan,
                                                    al,
                                                    p,
                                                    *(*(*CGlobals::CntCoes_Species
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize),
                                                    *(*(*(*His_D_CntCoes_Species.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize),
                                                );
                                                fflush(CGlobals::stdout);
                                            }
                                            p += 1;
                                        }
                                    }
                                }
                                al += 1;
                            }
                        }
                    }
                    wan += 1;
                }
            }
        }
    }
    'port_c_scope_24122: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
            'port_c_scope_24514: {
                Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_24517: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_24521: {
                            'port_c_scope_24522: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_24526: {
                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*CGlobals::CntCoes_Species
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_24124: {
        i = 0 as ::core::ffi::c_int;
        while i < dim_H + 5 as ::core::ffi::c_int {
            'port_c_scope_24480: {
                free(*U.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(U as *mut ::core::ffi::c_void);
    free(TmpVec1 as *mut ::core::ffi::c_void);
    free(TmpVec2 as *mut ::core::ffi::c_void);
    'port_c_scope_24128: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_24405: {
                'port_c_scope_24406: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_24421: {
                            free(*(*OLPtmp.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*OLPtmp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(OLPtmp as *mut ::core::ffi::c_void);
    'port_c_scope_24130: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_24344: {
                'port_c_scope_24345: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_24360: {
                            free(*(*D_CntCoes.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D_CntCoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D_CntCoes as *mut ::core::ffi::c_void);
    'port_c_scope_24132: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_24282: {
                'port_c_scope_24283: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_24298: {
                            free(*(*DCntCoes_Spe.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*DCntCoes_Spe.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(DCntCoes_Spe as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    'port_c_scope_24135: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_24242: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    'port_c_scope_24137: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_24209: {
                free(*My_A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(My_A as *mut ::core::ffi::c_void);
    'port_c_scope_24139: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_24175: {
                free(*IA.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(IA as *mut ::core::ffi::c_void);
    free(DIIS_coes as *mut ::core::ffi::c_void);
    if firsttime != 0 {
        'port_c_scope_24150: {
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    return CGlobals::Oopt_NormD[1 as ::core::ffi::c_int as usize];
}
unsafe extern "C" fn D_RCntCoes(
    mut CntCoes0: *mut *mut *mut ::core::ffi::c_double,
    mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut al0: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut TmpD: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut D0_CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    TmpD = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    D0_CntCoes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_19689: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_20536: {
                let fresh24 = &raw mut *D0_CntCoes.offset(i as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_20538: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_20542: {
                            let fresh25 =
                                &raw mut *(*D0_CntCoes.offset(i as isize)).offset(j as isize);
                            *fresh25 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_20510: {
            PrintMemory(
                b"D_RCntCoes: D0_CntCoes\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_19691: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_19929: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_19932: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                        'port_c_scope_20149: {
                            'port_c_scope_20150: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(Cwan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_20154: {
                                        p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                            .offset(Cwan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        sum = 0.0f64;
                                        'port_c_scope_20157: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_20179: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    Hwan = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                                    'port_c_scope_20183: {
                                                        be = 0 as ::core::ffi::c_int;
                                                        while be
                                                            < *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize)
                                                        {
                                                            'port_c_scope_20187: {
                                                                'port_c_scope_20188: {
                                                                    q = 0 as ::core::ffi::c_int;
                                                                    while q < *(*CGlobals::Spe_Specified_Num
                                                                        .offset(Hwan as isize))
                                                                    .offset(be as isize)
                                                                    {
                                                                        'port_c_scope_20192: {
                                                                            q0 = *(*(*CGlobals::Spe_Trans_Orbital.offset(Hwan as isize))
                                                                                .offset(be as isize))
                                                                                .offset(q as isize);
                                                                            sum0 = 0.0f64;
                                                                            'port_c_scope_20195: {
                                                                                spin = 0 as ::core::ffi::c_int;
                                                                                while spin
                                                                                    <= CGlobals::SpinP_switch
                                                                                {
                                                                                    'port_c_scope_20240: {
                                                                                        sum0 = sum0
                                                                                            + *(*(*(*(*CDM.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(al as isize))
                                                                                                .offset(be as isize)
                                                                                                * *(*(*(*(*H.offset(spin as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(p0 as isize))
                                                                                                    .offset(q0 as isize)
                                                                                            - *(*(*(*(*EDM.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(al as isize))
                                                                                                .offset(be as isize)
                                                                                                * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(p0 as isize))
                                                                                                    .offset(q0 as isize);
                                                                                    }
                                                                                    spin += 1;
                                                                                }
                                                                            }
                                                                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                                                                sum0 = 2.0f64 * sum0;
                                                                            }
                                                                            sum = sum
                                                                                + 2.0f64 * sum0
                                                                                    * *(*(*CntCoes0.offset(Mh_AN as isize)).offset(be as isize))
                                                                                        .offset(q as isize);
                                                                        }
                                                                        q += 1;
                                                                    }
                                                                }
                                                            }
                                                            be += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        *(*(*D0_CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = sum;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
                al = -(1 as ::core::ffi::c_int);
                'port_c_scope_19934: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                        'port_c_scope_19938: {
                            'port_c_scope_19939: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_CBasis.offset(Cwan as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_19943: {
                                        'port_c_scope_19944: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(Cwan as isize))
                                            .offset((al + 1 as ::core::ffi::c_int) as isize)
                                            {
                                                'port_c_scope_20087: {
                                                    *TmpD.offset(p as isize) = 0.0f64;
                                                }
                                                p += 1;
                                            }
                                        }
                                        al0 = al;
                                        'port_c_scope_19946: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_20017: {
                                                    al += 1;
                                                    'port_c_scope_20019: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_20023: {
                                                                *TmpD.offset(p as isize) = *TmpD
                                                                    .offset(p as isize)
                                                                    + *(*(*D0_CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                        al = al0;
                                        'port_c_scope_19948: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_19952: {
                                                    al += 1;
                                                    'port_c_scope_19954: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_19958: {
                                                                *(*(*D_CntCoes
                                                                    .offset(Mc_AN as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize) =
                                                                    *TmpD.offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if CGlobals::SCnt_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_19767: {
            'port_c_scope_19768: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_19772: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        al = -(1 as ::core::ffi::c_int);
                        'port_c_scope_19776: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                'port_c_scope_19780: {
                                    'port_c_scope_19781: {
                                        Mul0 = 0 as ::core::ffi::c_int;
                                        while Mul0
                                            < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                                .offset(L0 as isize)
                                        {
                                            'port_c_scope_19785: {
                                                'port_c_scope_19786: {
                                                    M0 = 0 as ::core::ffi::c_int;
                                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                        'port_c_scope_19790: {
                                                            al += 1;
                                                            if Mul0
                                                                != *(*CGlobals::Spe_Num_CBasis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                                    - 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19794: {
                                                                    'port_c_scope_19795: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al as isize)
                                                                        {
                                                                            'port_c_scope_19799: {
                                                                                *(*(*D_CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                    .offset(p as isize) = 0.0f64;
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        M0 += 1;
                                                    }
                                                }
                                            }
                                            Mul0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    free(TmpD as *mut ::core::ffi::c_void);
    'port_c_scope_19694: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_19706: {
                'port_c_scope_19707: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_19723: {
                            free(*(*D0_CntCoes.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D0_CntCoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D0_CntCoes as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn D_ACntCoes(
    mut CntCoes0: *mut *mut *mut ::core::ffi::c_double,
    mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double,
    mut DCntCoes_Spe: *mut *mut *mut ::core::ffi::c_double,
    mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut al0: ::core::ffi::c_int = 0;
    let mut be: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut TmpD: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut D0_CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut My_DCntCoes_Spe: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    TmpD = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    D0_CntCoes = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_13924: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_15290: {
                let fresh10 = &raw mut *D0_CntCoes.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15292: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15296: {
                            let fresh11 =
                                &raw mut *(*D0_CntCoes.offset(i as isize)).offset(j as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    My_DCntCoes_Spe = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_13926: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_15206: {
                let fresh12 = &raw mut *My_DCntCoes_Spe.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_15208: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15212: {
                            let fresh13 =
                                &raw mut *(*My_DCntCoes_Spe.offset(i as isize)).offset(j as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if firsttime != 0 {
        'port_c_scope_15171: {
            PrintMemory(
                b"D_RCntCoes: D0_CntCoes\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                    as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_13928: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14589: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_14592: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(Cwan as isize) {
                        'port_c_scope_14809: {
                            'port_c_scope_14810: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(Cwan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_14814: {
                                        p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                            .offset(Cwan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                        sum = 0.0f64;
                                        'port_c_scope_14817: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_14839: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    Hwan = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                                    'port_c_scope_14843: {
                                                        be = 0 as ::core::ffi::c_int;
                                                        while be
                                                            < *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize)
                                                        {
                                                            'port_c_scope_14847: {
                                                                'port_c_scope_14848: {
                                                                    q = 0 as ::core::ffi::c_int;
                                                                    while q < *(*CGlobals::Spe_Specified_Num
                                                                        .offset(Hwan as isize))
                                                                    .offset(be as isize)
                                                                    {
                                                                        'port_c_scope_14852: {
                                                                            q0 = *(*(*CGlobals::Spe_Trans_Orbital.offset(Hwan as isize))
                                                                                .offset(be as isize))
                                                                                .offset(q as isize);
                                                                            sum0 = 0.0f64;
                                                                            'port_c_scope_14855: {
                                                                                spin = 0 as ::core::ffi::c_int;
                                                                                while spin
                                                                                    <= CGlobals::SpinP_switch
                                                                                {
                                                                                    'port_c_scope_14900: {
                                                                                        sum0 = sum0
                                                                                            + *(*(*(*(*CDM.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(al as isize))
                                                                                                .offset(be as isize)
                                                                                                * *(*(*(*(*H.offset(spin as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(p0 as isize))
                                                                                                    .offset(q0 as isize)
                                                                                            - *(*(*(*(*EDM.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(al as isize))
                                                                                                .offset(be as isize)
                                                                                                * *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(Mc_AN as isize))
                                                                                                    .offset(h_AN as isize))
                                                                                                    .offset(p0 as isize))
                                                                                                    .offset(q0 as isize);
                                                                                    }
                                                                                    spin += 1;
                                                                                }
                                                                            }
                                                                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                                                                sum0 = 2.0f64 * sum0;
                                                                            }
                                                                            sum = sum
                                                                                + 2.0f64 * sum0
                                                                                    * *(*(*CntCoes0.offset(Mh_AN as isize)).offset(be as isize))
                                                                                        .offset(q as isize);
                                                                        }
                                                                        q += 1;
                                                                    }
                                                                }
                                                            }
                                                            be += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        *(*(*D0_CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = sum;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
                al = -(1 as ::core::ffi::c_int);
                'port_c_scope_14594: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                        'port_c_scope_14598: {
                            'port_c_scope_14599: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_CBasis.offset(Cwan as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_14603: {
                                        'port_c_scope_14604: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(Cwan as isize))
                                            .offset((al + 1 as ::core::ffi::c_int) as isize)
                                            {
                                                'port_c_scope_14747: {
                                                    *TmpD.offset(p as isize) = 0.0f64;
                                                }
                                                p += 1;
                                            }
                                        }
                                        al0 = al;
                                        'port_c_scope_14606: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_14677: {
                                                    al += 1;
                                                    'port_c_scope_14679: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_14683: {
                                                                *TmpD.offset(p as isize) = *TmpD
                                                                    .offset(p as isize)
                                                                    + *(*(*D0_CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                        al = al0;
                                        'port_c_scope_14608: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_14612: {
                                                    al += 1;
                                                    'port_c_scope_14614: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_14618: {
                                                                *(*(*D_CntCoes
                                                                    .offset(Mc_AN as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize) =
                                                                    *TmpD.offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    if CGlobals::SCnt_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_14432: {
            'port_c_scope_14433: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_14437: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        al = -(1 as ::core::ffi::c_int);
                        'port_c_scope_14441: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                'port_c_scope_14445: {
                                    'port_c_scope_14446: {
                                        Mul0 = 0 as ::core::ffi::c_int;
                                        while Mul0
                                            < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                                .offset(L0 as isize)
                                        {
                                            'port_c_scope_14450: {
                                                'port_c_scope_14451: {
                                                    M0 = 0 as ::core::ffi::c_int;
                                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                        'port_c_scope_14455: {
                                                            al += 1;
                                                            if Mul0
                                                                != *(*CGlobals::Spe_Num_CBasis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                                    - 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_14459: {
                                                                    'port_c_scope_14460: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al as isize)
                                                                        {
                                                                            'port_c_scope_14464: {
                                                                                *(*(*D_CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                    .offset(p as isize) = 0.0f64;
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        M0 += 1;
                                                    }
                                                }
                                            }
                                            Mul0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    'port_c_scope_13930: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_14374: {
                'port_c_scope_14375: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14379: {
                            'port_c_scope_14380: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_14384: {
                                        *(*(*My_DCntCoes_Spe.offset(wan as isize))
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
            wan += 1;
        }
    }
    'port_c_scope_13931: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14277: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_14280: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_14284: {
                            'port_c_scope_14285: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_14289: {
                                        *(*(*My_DCntCoes_Spe.offset(wan as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) += *(*(*D_CntCoes
                                            .offset(Mc_AN as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_13932: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_14175: {
                'port_c_scope_14176: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_14180: {
                            'port_c_scope_14181: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_14185: {
                                        MPI_Allreduce(
                                            (*(*My_DCntCoes_Spe.offset(wan as isize))
                                                .offset(al as isize))
                                            .offset(p as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            (*(*DCntCoes_Spe.offset(wan as isize))
                                                .offset(al as isize))
                                            .offset(p as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            &raw mut CGlobals::ompi_mpi_op_sum
                                                as *mut ::core::ffi::c_void
                                                as MPI_Op,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            wan += 1;
        }
    }
    'port_c_scope_13933: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14073: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_14076: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_14080: {
                            'port_c_scope_14081: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_14085: {
                                        *(*(*D_CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = *(*(*DCntCoes_Spe
                                            .offset(wan as isize))
                                        .offset(al as isize))
                                        .offset(p as isize);
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    free(TmpD as *mut ::core::ffi::c_void);
    'port_c_scope_13935: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_14012: {
                'port_c_scope_14013: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14028: {
                            free(*(*D0_CntCoes.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*D0_CntCoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(D0_CntCoes as *mut ::core::ffi::c_void);
    'port_c_scope_13937: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::SpeciesNum {
            'port_c_scope_13949: {
                'port_c_scope_13950: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_13966: {
                            free(*(*My_DCntCoes_Spe.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*My_DCntCoes_Spe.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(My_DCntCoes_Spe as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn NormD_RCnt(
    mut D_CntCoes: *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut My_NormD: ::core::ffi::c_double = 0.;
    let mut NormD: ::core::ffi::c_double = 0.;
    My_NormD = 0.0f64;
    'port_c_scope_19464: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_19500: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                al = -(1 as ::core::ffi::c_int);
                'port_c_scope_19504: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                        'port_c_scope_19508: {
                            'port_c_scope_19509: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_CBasis.offset(Cwan as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_19513: {
                                        'port_c_scope_19514: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_19518: {
                                                    al += 1;
                                                    'port_c_scope_19520: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_19524: {
                                                                My_NormD += *(*(*D_CntCoes
                                                                    .offset(Mc_AN as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize)
                                                                    * *(*(*D_CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Allreduce(
        &raw mut My_NormD as *const ::core::ffi::c_void,
        &raw mut NormD as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    return NormD;
}
unsafe extern "C" fn NormD_ACnt(
    mut DCntCoes_Spe: *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut My_NormD: ::core::ffi::c_double = 0.;
    let mut NormD: ::core::ffi::c_double = 0.;
    My_NormD = 0.0f64;
    'port_c_scope_13735: {
        Cwan = 0 as ::core::ffi::c_int;
        while Cwan < CGlobals::SpeciesNum {
            'port_c_scope_13749: {
                al = -(1 as ::core::ffi::c_int);
                'port_c_scope_13751: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(Cwan as isize) {
                        'port_c_scope_13755: {
                            'port_c_scope_13756: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_CBasis.offset(Cwan as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_13760: {
                                        'port_c_scope_13761: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_13765: {
                                                    al += 1;
                                                    'port_c_scope_13767: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < *(*CGlobals::Spe_Specified_Num
                                                            .offset(Cwan as isize))
                                                        .offset(al as isize)
                                                        {
                                                            'port_c_scope_13771: {
                                                                My_NormD += *(*(*DCntCoes_Spe
                                                                    .offset(Cwan as isize))
                                                                .offset(al as isize))
                                                                .offset(p as isize)
                                                                    * *(*(*DCntCoes_Spe
                                                                        .offset(Cwan as isize))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize);
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                }
                                                M0 += 1;
                                            }
                                        }
                                    }
                                    Mul0 += 1;
                                }
                            }
                        }
                        L0 += 1;
                    }
                }
            }
            Cwan += 1;
        }
    }
    NormD = My_NormD;
    return NormD;
}
unsafe extern "C" fn Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut x: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut y: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut da: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    x = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    y = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_18029: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_18650: {
                *x.offset(i as isize) = 0.0f64;
                *y.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    da = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_18031: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_18574: {
                let fresh23 = &raw mut *da.offset(i as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_18576: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
                        'port_c_scope_18580: {
                            *(*da.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if n == -(1 as ::core::ffi::c_int) {
        'port_c_scope_18086: {
            'port_c_scope_18523: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
                    'port_c_scope_18527: {
                        'port_c_scope_18528: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
                                'port_c_scope_18532: {
                                    *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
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
        'port_c_scope_18087: {
            'port_c_scope_18088: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18480: {
                        'port_c_scope_18481: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18485: {
                                    *(*da.offset(i as isize)).offset(j as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_18089: {
                k = 0 as ::core::ffi::c_int;
                while k <= n - 1 as ::core::ffi::c_int {
                    'port_c_scope_18351: {
                        w = 1.0f64 / *(*a.offset(k as isize)).offset(k as isize);
                        'port_c_scope_18353: {
                            i = k + 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_18357: {
                                    *(*a.offset(i as isize)).offset(k as isize) =
                                        w * *(*a.offset(i as isize)).offset(k as isize);
                                    'port_c_scope_18359: {
                                        j = k + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_18363: {
                                                *(*a.offset(i as isize)).offset(j as isize) = *(*a
                                                    .offset(i as isize))
                                                .offset(j as isize)
                                                    - *(*a.offset(i as isize)).offset(k as isize)
                                                        * *(*a.offset(k as isize))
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
            'port_c_scope_18090: {
                k = 0 as ::core::ffi::c_int;
                while k <= n {
                    'port_c_scope_18142: {
                        'port_c_scope_18143: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_18263: {
                                    if i == k {
                                        *y.offset(i as isize) = 1.0f64;
                                    } else {
                                        *y.offset(i as isize) = 0.0f64;
                                    }
                                    'port_c_scope_18265: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= i - 1 as ::core::ffi::c_int {
                                            'port_c_scope_18269: {
                                                *y.offset(i as isize) = *y.offset(i as isize)
                                                    - *(*a.offset(i as isize)).offset(j as isize)
                                                        * *y.offset(j as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_18144: {
                            i = n;
                            while 0 as ::core::ffi::c_int <= i {
                                'port_c_scope_18148: {
                                    *x.offset(i as isize) = *y.offset(i as isize);
                                    'port_c_scope_18150: {
                                        j = n;
                                        while i + 1 as ::core::ffi::c_int <= j {
                                            'port_c_scope_18196: {
                                                *x.offset(i as isize) = *x.offset(i as isize)
                                                    - *(*a.offset(i as isize)).offset(j as isize)
                                                        * *x.offset(j as isize);
                                            }
                                            j -= 1;
                                        }
                                    }
                                    *x.offset(i as isize) = *x.offset(i as isize)
                                        / *(*a.offset(i as isize)).offset(i as isize);
                                    *(*ia.offset(i as isize)).offset(k as isize) =
                                        *x.offset(i as isize);
                                }
                                i -= 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_18091: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18095: {
                        'port_c_scope_18096: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_18100: {
                                    *(*a.offset(i as isize)).offset(j as isize) =
                                        *(*da.offset(i as isize)).offset(j as isize);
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
    free(x as *mut ::core::ffi::c_void);
    free(y as *mut ::core::ffi::c_void);
    'port_c_scope_18035: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::orbitalOpt_History + 2 as ::core::ffi::c_int {
            'port_c_scope_18047: {
                free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(da as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Inverse_Mat(
    mut n: ::core::ffi::c_int,
    mut A0: *mut *mut ::core::ffi::c_double,
    mut IA0: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut work: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut lda: INTEGER = 0;
    let mut info: INTEGER = 0;
    let mut lwork: INTEGER = 0;
    let mut ipiv: *mut INTEGER = ::core::ptr::null_mut::<INTEGER>();
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    work = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    ipiv = malloc(
        (::core::mem::size_of::<INTEGER>() as size_t)
            .wrapping_mul((n + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut INTEGER;
    N = n + 1 as ::core::ffi::c_int;
    lda = N as INTEGER;
    lwork = N as INTEGER;
    'port_c_scope_12722: {
        i = 0 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12895: {
                'port_c_scope_12896: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12900: {
                            *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize) =
                                *(*A0.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dgetrf_(&raw mut N, &raw mut N, A, &raw mut lda, ipiv, &raw mut info);
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12855: {
            printf(
                b"error in dgetrf_() which is called from IS_Lanczos info=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    dgetri_(
        &raw mut N,
        A,
        &raw mut lda,
        ipiv,
        work,
        &raw mut lwork,
        &raw mut info,
    );
    if info != 0 as ::core::ffi::c_int {
        'port_c_scope_12809: {
            printf(
                b"error in dgetri_() which is called from IS_Lanczos info=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                info,
            );
        }
    }
    'port_c_scope_12727: {
        i = 0 as ::core::ffi::c_int;
        while i <= n {
            'port_c_scope_12758: {
                'port_c_scope_12759: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= n {
                        'port_c_scope_12763: {
                            *(*IA0.offset(i as isize)).offset(j as isize) =
                                *A.offset((i * (n + 1 as ::core::ffi::c_int) + j) as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    free(ipiv as *mut ::core::ffi::c_void);
    free(work as *mut ::core::ffi::c_void);
    free(A as *mut ::core::ffi::c_void);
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
        pub(super) static mut ompi_mpi_op_max: ompi_predefined_op_t;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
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
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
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
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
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
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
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
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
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
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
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
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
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
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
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
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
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
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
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
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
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
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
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
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
