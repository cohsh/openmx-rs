// Original source: source/Cluster_DFT_Dosout.c.
// /**********************************************************************
//   Cluster_DFT_Dosout.c:
//
//      Cluster_DFT_Dosout.c is a subroutine to set up density of states
//      based on cluster calculations
//
//   Log of Cluster_DFT_Dosout.c:
//
//      22/Nov/2001  Released by T.Ozaki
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
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Overlap_Cluster(
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster(
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
    );
    fn Hamiltonian_Cluster_NC(
        RH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        IH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        H: *mut *mut dcomplex,
        MP: *mut ::core::ffi::c_int,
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
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn malloc_multidimarray(
        r#type: *mut ::core::ffi::c_char,
        N: ::core::ffi::c_int,
        size: *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn free_multidimarray(
        p: *mut *mut ::core::ffi::c_void,
        N: ::core::ffi::c_int,
        size: *mut ::core::ffi::c_int,
    );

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
    fn MPI_Finalize() -> ::core::ffi::c_int;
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
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Cluster_DFT_Dosout(
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut time0: ::core::ffi::c_double = 0.;
    if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10886: {
            time0 = Cluster_Col_Dosout(SpinP_switch, nh, CntOLP);
        }
    } else if (SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_10889: {
            printf(
                b"Spin-orbit coupling is not supported for collinear DFT calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10892: {
            time0 = Cluster_NonCol_Dosout(SpinP_switch, nh, ImNL, CntOLP);
        }
    }
    return time0;
}
unsafe extern "C" fn Cluster_Col_Dosout(
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut n1min: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut iemin0: ::core::ffi::c_int = 0;
    let mut iemax0: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_ptr_size: ::core::ffi::c_int = 0;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_ko: ::core::ffi::c_int = 0;
    let mut i_ko: [::core::ffi::c_int; 10] = [0; 10];
    let mut H: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_H: ::core::ffi::c_int = 0;
    let mut i_H: [::core::ffi::c_int; 10] = [0; 10];
    let mut C: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_C: ::core::ffi::c_int = 0;
    let mut i_C: [::core::ffi::c_int; 10] = [0; 10];
    let mut Ctmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Ctmp: ::core::ffi::c_int = 0;
    let mut i_Ctmp: [::core::ffi::c_int; 10] = [0; 10];
    let mut CDM: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut N_CDM: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    let mut i_CDM: [::core::ffi::c_int; 10] = [0; 10];
    let mut SD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_SD: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    let mut i_SD: [::core::ffi::c_int; 10] = [0; 10];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Ovlp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Ovlp: ::core::ffi::c_int = 0;
    let mut i_Ovlp: [::core::ffi::c_int; 10] = [0; 10];
    let mut Sinv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Sinv: ::core::ffi::c_int = 0;
    let mut i_Sinv: [::core::ffi::c_int; 10] = [0; 10];
    let mut J: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_J: ::core::ffi::c_int = 0;
    let mut i_J: [::core::ffi::c_int; 10] = [0; 10];
    let mut fp_opt: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut file_opt: [::core::ffi::c_char; 500] = [0; 500];
    let mut sum: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut fSD: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut buf1: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut buf2: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut buf3: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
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
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_19819: {
            printf(b"Cluster_DFT_Dosout: start\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_15654: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_19780: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = n + 2 as ::core::ffi::c_int;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    N_ko = 2 as ::core::ffi::c_int;
    i_ko[0 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize];
    i_ko[1 as ::core::ffi::c_int as usize] = n2;
    ko = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_ko,
        &raw mut i_ko as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    N_H = 3 as ::core::ffi::c_int;
    i_H[0 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize];
    i_H[1 as ::core::ffi::c_int as usize] = n2;
    i_H[2 as ::core::ffi::c_int as usize] = n2;
    H = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_H,
        &raw mut i_H as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut ::core::ffi::c_double;
    N_C = 3 as ::core::ffi::c_int;
    i_C[0 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize];
    i_C[1 as ::core::ffi::c_int as usize] = n2;
    i_C[2 as ::core::ffi::c_int as usize] = n2;
    C = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_C,
        &raw mut i_C as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut ::core::ffi::c_double;
    N_Ctmp = 2 as ::core::ffi::c_int;
    i_Ctmp[0 as ::core::ffi::c_int as usize] = n2;
    i_Ctmp[1 as ::core::ffi::c_int as usize] = n2;
    Ctmp = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Ctmp,
        &raw mut i_Ctmp as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    N_CDM = 4 as ::core::ffi::c_int;
    i_CDM[0 as ::core::ffi::c_int as usize] = CGlobals::Matomnum + 1 as ::core::ffi::c_int;
    i_CDM[1 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize];
    i_CDM[2 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    i_CDM[3 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    CDM = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_CDM,
        &raw mut i_CDM as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    N_SD = 2 as ::core::ffi::c_int;
    i_SD[0 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize];
    i_SD[1 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    SD = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_SD,
        &raw mut i_SD as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    fSD = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_float;
    if myid == Host_ID {
        'port_c_scope_19406: {
            strcpy(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b".Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_eig as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_19456: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
            strcpy(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b".Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_19414: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    file_ptr_size = ::core::mem::size_of::<*mut FILE>() as ::core::ffi::c_int;
    MPI_Bcast(
        &raw mut fp_eig as *mut ::core::ffi::c_void,
        file_ptr_size,
        &raw mut CGlobals::ompi_mpi_byte as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    MPI_Bcast(
        &raw mut fp_ev as *mut ::core::ffi::c_void,
        file_ptr_size,
        &raw mut CGlobals::ompi_mpi_byte as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    if !(fp_eig.is_null() || fp_ev.is_null()) {
        if myid == Host_ID {
            'port_c_scope_19044: {
                fprintf(
                    fp_eig,
                    b"mode        1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    n,
                );
                fprintf(
                    fp_eig,
                    b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    SpinP_switch,
                );
                fprintf(
                    fp_eig,
                    b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                    CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
                );
                fprintf(
                    fp_eig,
                    b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                fprintf(
                    fp_eig,
                    b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::atomnum,
                );
                fprintf(
                    fp_eig,
                    b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_19053: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum {
                        'port_c_scope_19246: {
                            fprintf(
                                fp_eig,
                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::WhatSpecies.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::SpeciesNum,
                );
                fprintf(
                    fp_eig,
                    b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_19057: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::SpeciesNum {
                        'port_c_scope_19197: {
                            fprintf(
                                fp_eig,
                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::Spe_Total_CNO.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                MaxL = Supported_MaxL;
                fprintf(
                    fp_eig,
                    b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Supported_MaxL,
                );
                fprintf(
                    fp_eig,
                    b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_19062: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::SpeciesNum {
                        'port_c_scope_19120: {
                            'port_c_scope_19121: {
                                l = 0 as ::core::ffi::c_int;
                                while l <= MaxL {
                                    'port_c_scope_19133: {
                                        fprintf(
                                            fp_eig,
                                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                            *(*CGlobals::Spe_Num_CBasis.offset(i as isize))
                                                .offset(l as isize),
                                        );
                                    }
                                    l += 1;
                                }
                            }
                            fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::ChemP,
                );
                if !fp_opt.is_null() {
                    'port_c_scope_19079: {
                        fprintf(
                            fp_opt,
                            b"nspin   %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            SpinP_switch,
                        );
                        fprintf(
                            fp_opt,
                            b"N       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            n,
                        );
                    }
                }
                printf(b"write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
                printf(b"write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        Overlap_Cluster(CntOLP, CGlobals::S, MP);
        if myid == Host_ID {
            'port_c_scope_18875: {
                n = *(*CGlobals::S.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
                Eigen_lapack(
                    CGlobals::S,
                    *ko.offset(0 as ::core::ffi::c_int as isize),
                    n,
                    n,
                );
                'port_c_scope_18878: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_18958: {
                            if *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize)
                                < 0.0f64
                            {
                                *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(l as isize) = 1.0e-14f64;
                            }
                            *CGlobals::EV_S.offset(l as isize) =
                                *(*ko.offset(0 as ::core::ffi::c_int as isize)).offset(l as isize);
                        }
                        l += 1;
                    }
                }
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
                    'port_c_scope_18915: {
                        'port_c_scope_18916: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_18920: {
                                    printf(
                                        b" <Cluster_DFT_Dosout>  Eigenvalues of OLP  %2d  %18.15f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        l,
                                        *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(l as isize),
                                    );
                                }
                                l += 1;
                            }
                        }
                    }
                }
                'port_c_scope_18880: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_18884: {
                            *CGlobals::IEV_S.offset(l as isize) = 1.0f64
                                / sqrt(
                                    *(*ko.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(l as isize),
                                );
                        }
                        l += 1;
                    }
                }
            }
        }
        n1min = n;
        iemin = n;
        iemax = 1 as ::core::ffi::c_int;
        'port_c_scope_15697: {
            spin = 0 as ::core::ffi::c_int;
            while spin <= SpinP_switch {
                'port_c_scope_17125: {
                    Hamiltonian_Cluster(*nh.offset(spin as isize), *H.offset(spin as isize), MP);
                    if myid == Host_ID {
                        'port_c_scope_17129: {
                            if !fp_opt.is_null() {
                                'port_c_scope_18226: {
                                    CurrentOpt_Cluster(n, *H.offset(spin as isize), Ovlp, Sinv, J);
                                }
                            }
                            'port_c_scope_17131: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_18131: {
                                        'port_c_scope_18132: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_18136: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_18138: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_18159: {
                                                                sum = sum
                                                                    + *(*(*H
                                                                        .offset(spin as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(l as isize)
                                                                        * *(*CGlobals::S
                                                                            .offset(l as isize))
                                                                        .offset(j1 as isize)
                                                                        * *CGlobals::IEV_S
                                                                            .offset(j1 as isize);
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    *(*(*C.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = sum;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_17132: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_18034: {
                                        'port_c_scope_18035: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_18039: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_18041: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_18062: {
                                                                sum = sum
                                                                    + *CGlobals::IEV_S
                                                                        .offset(i1 as isize)
                                                                        * *(*CGlobals::S
                                                                            .offset(l as isize))
                                                                        .offset(i1 as isize)
                                                                        * *(*(*C.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(l as isize))
                                                                        .offset(j1 as isize);
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    *(*(*H.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = sum;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_17133: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_17980: {
                                        'port_c_scope_17981: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_17985: {
                                                    *(*(*C.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = *(*(*H
                                                        .offset(spin as isize))
                                                    .offset(i1 as isize))
                                                    .offset(j1 as isize);
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            EV_cut0 = Threshold_OLP_Eigen;
                            'port_c_scope_17135: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_17842: {
                                        if *CGlobals::EV_S.offset(i1 as isize) < EV_cut0 {
                                            'port_c_scope_17924: {
                                                *(*(*C.offset(spin as isize))
                                                    .offset(i1 as isize))
                                                .offset(i1 as isize) += pow(
                                                    *CGlobals::EV_S.offset(i1 as isize) / EV_cut0,
                                                    -2.0f64,
                                                ) - 1.0f64;
                                            }
                                        }
                                        if 1.0e+3f64
                                            < *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                                .offset(i1 as isize)
                                        {
                                            'port_c_scope_17846: {
                                                'port_c_scope_17847: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= n {
                                                        'port_c_scope_17867: {
                                                            *(*(*C.offset(spin as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize) = 0.0f64;
                                                            *(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize) = 0.0f64;
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                                *(*(*C.offset(spin as isize))
                                                    .offset(i1 as isize))
                                                .offset(i1 as isize) = 1.0e+4f64;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            n1 = n;
                            Eigen_lapack(
                                *C.offset(spin as isize),
                                *ko.offset(spin as isize),
                                n1,
                                n1,
                            );
                            'port_c_scope_17138: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_17765: {
                                        'port_c_scope_17766: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n1 {
                                                'port_c_scope_17770: {
                                                    *(*(*H.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = *(*(*C
                                                        .offset(spin as isize))
                                                    .offset(i1 as isize))
                                                    .offset(j1 as isize);
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID
                            {
                                'port_c_scope_17719: {
                                    'port_c_scope_17720: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= n {
                                            'port_c_scope_17724: {
                                                printf(
                                                    b" <Cluster_DFT_Dosout>  Eigenvalues of H spin=%2d  %2d  %18.15f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    spin,
                                                    l,
                                                    *(*ko.offset(spin as isize)).offset(l as isize),
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                            }
                            if n1min > n1 {
                                n1min = n1;
                            }
                            iemin0 = 1 as ::core::ffi::c_int;
                            'port_c_scope_17142: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 < n1 {
                                    if *(*ko.offset(spin as isize)).offset(i1 as isize)
                                        > CGlobals::ChemP
                                            + CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize]
                                    {
                                        iemin0 = i1 - 1 as ::core::ffi::c_int;
                                        break;
                                    } else {
                                        i1 += 1;
                                    }
                                }
                            }
                            if iemin0 < 1 as ::core::ffi::c_int {
                                iemin0 = 1 as ::core::ffi::c_int;
                            }
                            iemax0 = n1;
                            'port_c_scope_17145: {
                                i1 = iemin0;
                                while i1 < n1 {
                                    if *(*ko.offset(spin as isize)).offset(i1 as isize)
                                        > CGlobals::ChemP
                                            + CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize]
                                    {
                                        iemax0 = i1;
                                        break;
                                    } else {
                                        i1 += 1;
                                    }
                                }
                            }
                            if iemax0 > n1 {
                                iemax0 = n1;
                            }
                            if iemin > iemin0 {
                                iemin = iemin0;
                            }
                            if iemax < iemax0 {
                                iemax = iemax0;
                            }
                            'port_c_scope_17149: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_17542: {
                                        'port_c_scope_17543: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_17547: {
                                                    *(*(*C.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = 0.0f64;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_17150: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_17442: {
                                        'port_c_scope_17443: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n1 {
                                                'port_c_scope_17447: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_17449: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_17471: {
                                                                sum = sum
                                                                    + *(*CGlobals::S
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize)
                                                                        * *CGlobals::IEV_S
                                                                            .offset(l as isize)
                                                                        * *(*(*H.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(l as isize))
                                                                        .offset(j1 as isize);
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    *(*(*C.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = sum;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            if !fp_opt.is_null() {
                                'port_c_scope_17153: {
                                    'port_c_scope_17154: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 3 as ::core::ffi::c_int {
                                            'port_c_scope_17158: {
                                                'port_c_scope_17159: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_17335: {
                                                            'port_c_scope_17336: {
                                                                j1 = 1 as ::core::ffi::c_int;
                                                                while j1 <= n {
                                                                    'port_c_scope_17340: {
                                                                        *(*(*H.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(i1 as isize))
                                                                        .offset(j1 as isize) =
                                                                            0.0f64;
                                                                        'port_c_scope_17342: {
                                                                            i = 1 as ::core::ffi::c_int;
                                                                            while i <= n {
                                                                                'port_c_scope_17346: {
                                                                                    *(*(*H.offset(spin as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize)
                                                                                        += *(*(*J.offset(k as isize)).offset(i1 as isize))
                                                                                            .offset(i as isize)
                                                                                            * *(*(*C.offset(spin as isize)).offset(i as isize))
                                                                                                .offset(j1 as isize);
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    j1 += 1;
                                                                }
                                                            }
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                                'port_c_scope_17160: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_17245: {
                                                            'port_c_scope_17246: {
                                                                j1 = 1 as ::core::ffi::c_int;
                                                                while j1 <= n {
                                                                    'port_c_scope_17250: {
                                                                        *(*Ctmp
                                                                            .offset(i1 as isize))
                                                                        .offset(j1 as isize) =
                                                                            0.0f64;
                                                                        'port_c_scope_17252: {
                                                                            i = 1 as ::core::ffi::c_int;
                                                                            while i <= n {
                                                                                'port_c_scope_17256: {
                                                                                    *(*Ctmp.offset(i1 as isize)).offset(j1 as isize)
                                                                                        += *(*(*C.offset(spin as isize)).offset(i as isize))
                                                                                            .offset(i1 as isize)
                                                                                            * *(*(*H.offset(spin as isize)).offset(i as isize))
                                                                                                .offset(j1 as isize);
                                                                                }
                                                                                i += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    j1 += 1;
                                                                }
                                                            }
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_opt,
                                                    b"<barJ.spin=%d.axis=%d\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    spin,
                                                    k + 1 as ::core::ffi::c_int,
                                                );
                                                'port_c_scope_17162: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_17180: {
                                                            'port_c_scope_17181: {
                                                                j1 = 1 as ::core::ffi::c_int;
                                                                while j1 <= n {
                                                                    'port_c_scope_17193: {
                                                                        fprintf(
                                                                            fp_opt,
                                                                            b"%lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                            *(*Ctmp.offset(i1 as isize)).offset(j1 as isize),
                                                                        );
                                                                    }
                                                                    j1 += 1;
                                                                }
                                                            }
                                                            fprintf(
                                                                fp_opt,
                                                                b"\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp_opt,
                                                    b"barJ.spin=%d.dim=%d>\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    spin,
                                                    k + 1 as ::core::ffi::c_int,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                spin += 1;
            }
        }
        if myid == Host_ID {
            'port_c_scope_17096: {
                if iemax > n1min {
                    iemax = n1min;
                }
                printf(
                    b"iemin iemax= %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    iemin,
                    iemax,
                );
            }
        }
        MPI_Bcast(
            &raw mut iemin as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
            Host_ID,
            CGlobals::mpi_comm_level1,
        );
        MPI_Bcast(
            &raw mut iemax as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
            Host_ID,
            CGlobals::mpi_comm_level1,
        );
        if myid == Host_ID {
            'port_c_scope_16964: {
                fprintf(
                    fp_eig,
                    b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    iemin,
                    iemax,
                );
                fprintf(
                    fp_eig,
                    b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_16967: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_16979: {
                            fprintf(
                                fp_eig,
                                b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            );
                            'port_c_scope_16981: {
                                ie = iemin;
                                while ie <= iemax {
                                    'port_c_scope_16993: {
                                        fprintf(
                                            fp_eig,
                                            b"%lf \0" as *const u8 as *const ::core::ffi::c_char,
                                            *(*ko.offset(spin as isize)).offset(ie as isize),
                                        );
                                    }
                                    ie += 1;
                                }
                            }
                            fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        spin += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        'port_c_scope_15702: {
            spin = 0 as ::core::ffi::c_int;
            while spin <= SpinP_switch {
                'port_c_scope_16810: {
                    'port_c_scope_16811: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= n {
                            'port_c_scope_16908: {
                                'port_c_scope_16909: {
                                    j1 = 0 as ::core::ffi::c_int;
                                    while j1 <= n {
                                        'port_c_scope_16913: {
                                            *(*Ctmp.offset(i1 as isize)).offset(j1 as isize) =
                                                *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                                    .offset(j1 as isize);
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_16812: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= n {
                            'port_c_scope_16868: {
                                MPI_Bcast(
                                    (*Ctmp.offset(i1 as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    n + 1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    CGlobals::mpi_comm_level1,
                                );
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_16813: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= n {
                            'port_c_scope_16817: {
                                'port_c_scope_16818: {
                                    j1 = 0 as ::core::ffi::c_int;
                                    while j1 <= n {
                                        'port_c_scope_16822: {
                                            *(*(*C.offset(spin as isize)).offset(i1 as isize))
                                                .offset(j1 as isize) =
                                                *(*Ctmp.offset(i1 as isize)).offset(j1 as isize);
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                }
                spin += 1;
            }
        }
        'port_c_scope_15703: {
            spin = 0 as ::core::ffi::c_int;
            while spin <= SpinP_switch {
                'port_c_scope_16130: {
                    'port_c_scope_16131: {
                        k = iemin;
                        while k <= iemax {
                            'port_c_scope_16135: {
                                'port_c_scope_16136: {
                                    MA_AN = 1 as ::core::ffi::c_int;
                                    while MA_AN <= CGlobals::Matomnum {
                                        'port_c_scope_16598: {
                                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            Anum = *MP.offset(GA_AN as isize);
                                            'port_c_scope_16603: {
                                                LB_AN = 0 as ::core::ffi::c_int;
                                                while LB_AN
                                                    <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                {
                                                    'port_c_scope_16607: {
                                                        GB_AN = *(*CGlobals::natn
                                                            .offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(GB_AN as isize);
                                                        tnoB = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        Bnum = *MP.offset(GB_AN as isize);
                                                        'port_c_scope_16612: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tnoA {
                                                                'port_c_scope_16616: {
                                                                    'port_c_scope_16617: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tnoB {
                                                                            'port_c_scope_16621: {
                                                                                dum = *(*(*C.offset(spin as isize))
                                                                                    .offset((Anum + i) as isize))
                                                                                    .offset(k as isize)
                                                                                    * *(*(*C.offset(spin as isize)).offset((Bnum + j) as isize))
                                                                                        .offset(k as isize);
                                                                                *(*(*(*CDM.offset(MA_AN as isize)).offset(LB_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = dum;
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    LB_AN += 1;
                                                }
                                            }
                                        }
                                        MA_AN += 1;
                                    }
                                }
                                'port_c_scope_16137: {
                                    GA_AN = 1 as ::core::ffi::c_int;
                                    while GA_AN <= CGlobals::atomnum {
                                        'port_c_scope_16540: {
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            'port_c_scope_16543: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                    'port_c_scope_16547: {
                                                        *(*SD.offset(GA_AN as isize))
                                                            .offset(i1 as isize) = 0.0f64;
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        GA_AN += 1;
                                    }
                                }
                                'port_c_scope_16138: {
                                    MA_AN = 1 as ::core::ffi::c_int;
                                    while MA_AN <= CGlobals::Matomnum {
                                        'port_c_scope_16373: {
                                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            'port_c_scope_16377: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 < tnoA {
                                                    'port_c_scope_16381: {
                                                        'port_c_scope_16382: {
                                                            LB_AN = 0 as ::core::ffi::c_int;
                                                            while LB_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(GA_AN as isize)
                                                            {
                                                                'port_c_scope_16386: {
                                                                    GB_AN = *(*CGlobals::natn
                                                                        .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize);
                                                                    wanB = *CGlobals::WhatSpecies
                                                                        .offset(GB_AN as isize);
                                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                                        .offset(wanB as isize);
                                                                    'port_c_scope_16390: {
                                                                        j1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while j1 < tnoB {
                                                                            'port_c_scope_16394: {
                                                                                *(*SD.offset(GA_AN as isize)).offset(i1 as isize)
                                                                                    += *(*(*(*CDM.offset(MA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize)
                                                                                        * *(*(*(*CntOLP.offset(MA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i1 as isize))
                                                                                            .offset(j1 as isize);
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                LB_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        MA_AN += 1;
                                    }
                                }
                                i_vec[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                                i_vec[1 as ::core::ffi::c_int as usize] =
                                    i_vec[2 as ::core::ffi::c_int as usize];
                                i_vec[0 as ::core::ffi::c_int as usize] =
                                    i_vec[1 as ::core::ffi::c_int as usize];
                                if myid == Host_ID {
                                    fwrite(
                                        &raw mut i_vec as *mut ::core::ffi::c_int
                                            as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                        3 as size_t,
                                        fp_ev,
                                    );
                                }
                                'port_c_scope_16141: {
                                    GA_AN = 1 as ::core::ffi::c_int;
                                    while GA_AN <= CGlobals::atomnum {
                                        'port_c_scope_16145: {
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            ID = *CGlobals::G2ID.offset(GA_AN as isize);
                                            if ID == myid {
                                                'port_c_scope_16221: {
                                                    'port_c_scope_16222: {
                                                        i1 = 0 as ::core::ffi::c_int;
                                                        while i1 < tnoA {
                                                            'port_c_scope_16271: {
                                                                *fSD.offset(i1 as isize) = *(*SD
                                                                    .offset(GA_AN as isize))
                                                                .offset(i1 as isize)
                                                                    as ::core::ffi::c_float;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                    if myid != Host_ID {
                                                        'port_c_scope_16225: {
                                                            tag = 999 as ::core::ffi::c_int;
                                                            MPI_Isend(
                                                                fSD.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as *mut ::core::ffi::c_float
                                                                    as *const ::core::ffi::c_void,
                                                                tnoA,
                                                                &raw mut CGlobals::ompi_mpi_float
                                                                    as *mut ::core::ffi::c_void
                                                                    as MPI_Datatype,
                                                                Host_ID,
                                                                tag,
                                                                CGlobals::mpi_comm_level1,
                                                                &raw mut request,
                                                            );
                                                            MPI_Wait(
                                                                &raw mut request,
                                                                &raw mut stat,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            if myid == Host_ID && ID != Host_ID {
                                                'port_c_scope_16177: {
                                                    tag = 999 as ::core::ffi::c_int;
                                                    MPI_Recv(
                                                        fSD.offset(0 as ::core::ffi::c_int as isize)
                                                            as *mut ::core::ffi::c_float
                                                            as *mut ::core::ffi::c_void,
                                                        tnoA,
                                                        &raw mut CGlobals::ompi_mpi_float
                                                            as *mut ::core::ffi::c_void
                                                            as MPI_Datatype,
                                                        ID,
                                                        tag,
                                                        CGlobals::mpi_comm_level1,
                                                        &raw mut stat,
                                                    );
                                                }
                                            }
                                            if myid == Host_ID {
                                                fwrite(
                                                    fSD as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_float>()
                                                        as size_t,
                                                    tnoA as size_t,
                                                    fp_ev,
                                                );
                                            }
                                            MPI_Barrier(CGlobals::mpi_comm_level1);
                                        }
                                        GA_AN += 1;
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
    if myid == Host_ID {
        'port_c_scope_16091: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
            if !fp_ev.is_null() {
                fclose(fp_ev);
            }
            if !fp_opt.is_null() {
                fclose(fp_opt);
            }
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_15707: {
        spin = 0 as ::core::ffi::c_int;
        while spin < i_ko[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_16059: {
                free(*ko.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_15709: {
        spin = 0 as ::core::ffi::c_int;
        while spin < i_H[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15994: {
                'port_c_scope_15995: {
                    i = 0 as ::core::ffi::c_int;
                    while i < i_H[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16010: {
                            free(*(*H.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*H.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_15711: {
        spin = 0 as ::core::ffi::c_int;
        while spin < i_C[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15928: {
                'port_c_scope_15929: {
                    i = 0 as ::core::ffi::c_int;
                    while i < i_C[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15945: {
                            free(*(*C.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*C.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_15713: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Ctmp[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15894: {
                free(*Ctmp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Ctmp as *mut ::core::ffi::c_void);
    'port_c_scope_15715: {
        i = 0 as ::core::ffi::c_int;
        while i < i_CDM[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15792: {
                'port_c_scope_15793: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_CDM[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15808: {
                            'port_c_scope_15809: {
                                k = 0 as ::core::ffi::c_int;
                                while k < i_CDM[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_15829: {
                                        free(
                                            *(*(*CDM.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(*(*CDM.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CDM.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CDM as *mut ::core::ffi::c_void);
    'port_c_scope_15717: {
        i = 0 as ::core::ffi::c_int;
        while i < i_SD[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15757: {
                free(*SD.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SD as *mut ::core::ffi::c_void);
    free(fSD as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn Cluster_NonCol_Dosout(
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut n1min: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut iemin0: ::core::ffi::c_int = 0;
    let mut iemax0: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_ptr_size: ::core::ffi::c_int = 0;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut N_ko: ::core::ffi::c_int = 0;
    let mut i_ko: [::core::ffi::c_int; 10] = [0; 10];
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut N_H: ::core::ffi::c_int = 0;
    let mut i_H: [::core::ffi::c_int; 10] = [0; 10];
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut N_C: ::core::ffi::c_int = 0;
    let mut i_C: [::core::ffi::c_int; 10] = [0; 10];
    let mut Ctmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Ctmp: ::core::ffi::c_int = 0;
    let mut i_Ctmp: [::core::ffi::c_int; 10] = [0; 10];
    let mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut N_CDM: ::core::ffi::c_int = 0;
    let mut i_CDM: [::core::ffi::c_int; 10] = [0; 10];
    let mut SD: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_SD: ::core::ffi::c_int = 0;
    let mut i_SD: [::core::ffi::c_int; 10] = [0; 10];
    let mut SDup: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut SDdn: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut sum_r: ::core::ffi::c_double = 0.;
    let mut sum_i: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut fSD: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut file_eig: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_ev: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf1: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut buf2: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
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
    printf(b"Cluster_DFT_Dosout: start\n\0" as *const u8 as *const ::core::ffi::c_char);
    fflush(CGlobals::stdout);
    dtime(&raw mut TStime);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_10955: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15482: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    N_ko = 1 as ::core::ffi::c_int;
    i_ko[0 as ::core::ffi::c_int as usize] = n2;
    ko = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_ko,
        &raw mut i_ko as *mut ::core::ffi::c_int,
    ) as *mut ::core::ffi::c_double;
    N_H = 2 as ::core::ffi::c_int;
    i_H[0 as ::core::ffi::c_int as usize] = n2;
    i_H[1 as ::core::ffi::c_int as usize] = n2;
    H = malloc_multidimarray(
        b"dcomplex\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_H,
        &raw mut i_H as *mut ::core::ffi::c_int,
    ) as *mut *mut dcomplex;
    N_C = 2 as ::core::ffi::c_int;
    i_C[0 as ::core::ffi::c_int as usize] = n2;
    i_C[1 as ::core::ffi::c_int as usize] = n2;
    C = malloc_multidimarray(
        b"dcomplex\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_C,
        &raw mut i_C as *mut ::core::ffi::c_int,
    ) as *mut *mut dcomplex;
    N_Ctmp = 2 as ::core::ffi::c_int;
    i_Ctmp[0 as ::core::ffi::c_int as usize] = n2;
    i_Ctmp[1 as ::core::ffi::c_int as usize] = n2;
    Ctmp = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Ctmp,
        &raw mut i_Ctmp as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    N_CDM = 5 as ::core::ffi::c_int;
    i_CDM[0 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_CDM[1 as ::core::ffi::c_int as usize] = CGlobals::Matomnum + 1 as ::core::ffi::c_int;
    i_CDM[2 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize];
    i_CDM[3 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    i_CDM[4 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    CDM = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_CDM,
        &raw mut i_CDM as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    N_SD = 3 as ::core::ffi::c_int;
    i_SD[0 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_SD[1 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize];
    i_SD[2 as ::core::ffi::c_int as usize] = CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize];
    SD = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_SD,
        &raw mut i_SD as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut ::core::ffi::c_double;
    SDup = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10986: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] {
            'port_c_scope_15180: {
                let fresh0 = &raw mut *SDup.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    SDdn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10988: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] {
            'port_c_scope_15132: {
                let fresh1 = &raw mut *SDdn.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    fSD = malloc(
        (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_float;
    if myid == Host_ID {
        'port_c_scope_15006: {
            strcpy(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b".Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_eig as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig.is_null() {
                'port_c_scope_15067: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
            strcpy(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b".Dos.vec\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
            fp_ev = fopen(
                &raw mut file_ev as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_ev.is_null() {
                'port_c_scope_15014: {
                    printf(
                        b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_ev as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    file_ptr_size = ::core::mem::size_of::<*mut FILE>() as ::core::ffi::c_int;
    MPI_Bcast(
        &raw mut fp_eig as *mut ::core::ffi::c_void,
        file_ptr_size,
        &raw mut CGlobals::ompi_mpi_byte as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    MPI_Bcast(
        &raw mut fp_ev as *mut ::core::ffi::c_void,
        file_ptr_size,
        &raw mut CGlobals::ompi_mpi_byte as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    if !(fp_eig.is_null() || fp_ev.is_null()) {
        if myid == Host_ID {
            'port_c_scope_14607: {
                fprintf(
                    fp_eig,
                    b"mode        1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"NonCol      1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"N           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    n,
                );
                fprintf(
                    fp_eig,
                    b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int,
                );
                fprintf(
                    fp_eig,
                    b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                    CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
                );
                fprintf(
                    fp_eig,
                    b"Kgrid       %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                    1 as ::core::ffi::c_int,
                );
                fprintf(
                    fp_eig,
                    b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::atomnum,
                );
                fprintf(
                    fp_eig,
                    b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_14616: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum {
                        'port_c_scope_14842: {
                            fprintf(
                                fp_eig,
                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::WhatSpecies.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"\nWhatSpecies>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"SpeciesNum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::SpeciesNum,
                );
                fprintf(
                    fp_eig,
                    b"<Spe_Total_CNO\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_14620: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::SpeciesNum {
                        'port_c_scope_14791: {
                            fprintf(
                                fp_eig,
                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::Spe_Total_CNO.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"\nSpe_Total_CNO>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                MaxL = Supported_MaxL;
                fprintf(
                    fp_eig,
                    b"MaxL           %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Supported_MaxL,
                );
                fprintf(
                    fp_eig,
                    b"<Spe_Num_CBasis\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_14625: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::SpeciesNum {
                        'port_c_scope_14712: {
                            'port_c_scope_14713: {
                                l = 0 as ::core::ffi::c_int;
                                while l <= MaxL {
                                    'port_c_scope_14725: {
                                        fprintf(
                                            fp_eig,
                                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                            *(*CGlobals::Spe_Num_CBasis.offset(i as isize))
                                                .offset(l as isize),
                                        );
                                    }
                                    l += 1;
                                }
                            }
                            fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"Spe_Num_CBasis>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_eig,
                    b"ChemP       %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::ChemP,
                );
                fprintf(
                    fp_eig,
                    b"<SpinAngle\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_14629: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= CGlobals::atomnum {
                        'port_c_scope_14655: {
                            fprintf(
                                fp_eig,
                                b"%lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::Angle0_Spin.offset(i as isize),
                                *CGlobals::Angle1_Spin.offset(i as isize),
                            );
                        }
                        i += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"SpinAngle>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                printf(b"write eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char);
                printf(b"write eigenvectors\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
        }
        Overlap_Cluster(CntOLP, CGlobals::S, MP);
        if myid == Host_ID {
            'port_c_scope_14446: {
                n = *(*CGlobals::S.offset(0 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int;
                Eigen_lapack(CGlobals::S, ko, n, n);
                'port_c_scope_14449: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_14524: {
                            if *ko.offset(l as isize) < 0.0f64 {
                                *ko.offset(l as isize) = 1.0e-14f64;
                            }
                            *CGlobals::EV_S.offset(l as isize) = *ko.offset(l as isize);
                        }
                        l += 1;
                    }
                }
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
                    'port_c_scope_14483: {
                        'port_c_scope_14484: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= n {
                                'port_c_scope_14488: {
                                    printf(
                                        b"  <Cluster_DFT_Dosout>  Eigenvalues of OLP  %2d  %18.15f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        l,
                                        *ko.offset(l as isize),
                                    );
                                }
                                l += 1;
                            }
                        }
                    }
                }
                'port_c_scope_14451: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_14455: {
                            *CGlobals::IEV_S.offset(l as isize) =
                                1.0f64 / sqrt(*ko.offset(l as isize));
                        }
                        l += 1;
                    }
                }
            }
        }
        Hamiltonian_Cluster_NC(nh, ImNL, H, MP);
        if myid == Host_ID {
            'port_c_scope_13372: {
                'port_c_scope_13373: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_14250: {
                            'port_c_scope_14251: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_14255: {
                                        'port_c_scope_14256: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= 1 as ::core::ffi::c_int {
                                                'port_c_scope_14260: {
                                                    sum_r = 0.0f64;
                                                    sum_i = 0.0f64;
                                                    'port_c_scope_14263: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_14308: {
                                                                sum_r = sum_r
                                                                    + (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                            (l + k * n) as isize,
                                                                        ))
                                                                    .r * *(*CGlobals::S
                                                                        .offset(l as isize))
                                                                    .offset(j1 as isize)
                                                                        * *CGlobals::IEV_S
                                                                            .offset(j1 as isize);
                                                                sum_i = sum_i
                                                                    + (*(*H.offset(i1 as isize))
                                                                        .offset(
                                                                            (l + k * n) as isize,
                                                                        ))
                                                                    .i * *(*CGlobals::S
                                                                        .offset(l as isize))
                                                                    .offset(j1 as isize)
                                                                        * *CGlobals::IEV_S
                                                                            .offset(j1 as isize);
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    jj1 = 2 as ::core::ffi::c_int * j1
                                                        - 1 as ::core::ffi::c_int
                                                        + k;
                                                    (*(*C.offset(i1 as isize))
                                                        .offset(jj1 as isize))
                                                    .r = sum_r;
                                                    (*(*C.offset(i1 as isize))
                                                        .offset(jj1 as isize))
                                                    .i = sum_i;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_13374: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_14067: {
                            'port_c_scope_14068: {
                                k = 0 as ::core::ffi::c_int;
                                while k <= 1 as ::core::ffi::c_int {
                                    'port_c_scope_14072: {
                                        ii1 = 2 as ::core::ffi::c_int * i1
                                            - 1 as ::core::ffi::c_int
                                            + k;
                                        'port_c_scope_14074: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= 2 as ::core::ffi::c_int * n {
                                                'port_c_scope_14078: {
                                                    sum_r = 0.0f64;
                                                    sum_i = 0.0f64;
                                                    'port_c_scope_14081: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_14114: {
                                                                sum_r = sum_r
                                                                    + *CGlobals::IEV_S
                                                                        .offset(i1 as isize)
                                                                        * *(*CGlobals::S
                                                                            .offset(l as isize))
                                                                        .offset(i1 as isize)
                                                                        * (*(*C.offset(
                                                                            (l + k * n) as isize,
                                                                        ))
                                                                        .offset(j1 as isize))
                                                                        .r;
                                                                sum_i = sum_i
                                                                    + *CGlobals::IEV_S
                                                                        .offset(i1 as isize)
                                                                        * *(*CGlobals::S
                                                                            .offset(l as isize))
                                                                        .offset(i1 as isize)
                                                                        * (*(*C.offset(
                                                                            (l + k * n) as isize,
                                                                        ))
                                                                        .offset(j1 as isize))
                                                                        .i;
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    (*(*H.offset(ii1 as isize))
                                                        .offset(j1 as isize))
                                                    .r = sum_r;
                                                    (*(*H.offset(ii1 as isize))
                                                        .offset(j1 as isize))
                                                    .i = sum_i;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_13375: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_13992: {
                            'port_c_scope_13993: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_13997: {
                                        (*(*C.offset(i1 as isize)).offset(j1 as isize)).r =
                                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).r;
                                        (*(*C.offset(i1 as isize)).offset(j1 as isize)).i =
                                            (*(*H.offset(i1 as isize)).offset(j1 as isize)).i;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                EV_cut0 = Threshold_OLP_Eigen;
                'port_c_scope_13377: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_13729: {
                            if *CGlobals::EV_S.offset(i1 as isize) < EV_cut0 {
                                'port_c_scope_13896: {
                                    (*(*C.offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .r +=
                                        pow(*CGlobals::EV_S.offset(i1 as isize) / EV_cut0, -2.0f64)
                                            - 1.0f64;
                                    (*(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize))
                                    .r +=
                                        pow(*CGlobals::EV_S.offset(i1 as isize) / EV_cut0, -2.0f64)
                                            - 1.0f64;
                                }
                            }
                            if 1.0e+3f64
                                < (*(*C.offset(
                                    (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .offset(
                                    (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                        as isize,
                                ))
                                .r
                            {
                                'port_c_scope_13733: {
                                    'port_c_scope_13734: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_13788: {
                                                *(*C.offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(j1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                                *(*C.offset(j1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ) = Complex(0.0f64, 0.0f64);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                    *(*C.offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                                    .offset(
                                        (2 as ::core::ffi::c_int * i1 - 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) = Complex(1.0e+4f64, 0.0f64);
                                    *(*C.offset((2 as ::core::ffi::c_int * i1) as isize))
                                        .offset((2 as ::core::ffi::c_int * i1) as isize) =
                                        Complex(1.0e+4f64, 0.0f64);
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                n1 = 2 as ::core::ffi::c_int * n;
                EigenBand_lapack(C, ko, n1, n1, 1 as ::core::ffi::c_int);
                'port_c_scope_13380: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n1 {
                        'port_c_scope_13631: {
                            'port_c_scope_13632: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n1 {
                                    'port_c_scope_13636: {
                                        (*(*H.offset(i1 as isize)).offset(j1 as isize)).r =
                                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).r;
                                        (*(*H.offset(i1 as isize)).offset(j1 as isize)).i =
                                            (*(*C.offset(i1 as isize)).offset(j1 as isize)).i;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_13381: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_13576: {
                            'port_c_scope_13577: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_13581: {
                                        (*(*C.offset(i1 as isize)).offset(j1 as isize)).r = 0.0f64;
                                        (*(*C.offset(i1 as isize)).offset(j1 as isize)).i = 0.0f64;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_13382: {
                    k = 0 as ::core::ffi::c_int;
                    while k <= 1 as ::core::ffi::c_int {
                        'port_c_scope_13386: {
                            'port_c_scope_13387: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_13391: {
                                        'port_c_scope_13392: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n1 {
                                                'port_c_scope_13396: {
                                                    sum_r = 0.0f64;
                                                    sum_i = 0.0f64;
                                                    'port_c_scope_13399: {
                                                        l = 1 as ::core::ffi::c_int;
                                                        while l <= n {
                                                            'port_c_scope_13445: {
                                                                sum_r = sum_r
                                                                    + *(*CGlobals::S.offset(i1 as isize)).offset(l as isize)
                                                                        * *CGlobals::IEV_S.offset(l as isize)
                                                                        * (*(*H
                                                                            .offset(
                                                                                (2 as ::core::ffi::c_int * (l - 1 as ::core::ffi::c_int)
                                                                                    + 1 as ::core::ffi::c_int + k) as isize,
                                                                            ))
                                                                            .offset(j1 as isize))
                                                                            .r;
                                                                sum_i = sum_i
                                                                    + *(*CGlobals::S.offset(i1 as isize)).offset(l as isize)
                                                                        * *CGlobals::IEV_S.offset(l as isize)
                                                                        * (*(*H
                                                                            .offset(
                                                                                (2 as ::core::ffi::c_int * (l - 1 as ::core::ffi::c_int)
                                                                                    + 1 as ::core::ffi::c_int + k) as isize,
                                                                            ))
                                                                            .offset(j1 as isize))
                                                                            .i;
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    (*(*C.offset((i1 + k * n) as isize))
                                                        .offset(j1 as isize))
                                                    .r = sum_r;
                                                    (*(*C.offset((i1 + k * n) as isize))
                                                        .offset(j1 as isize))
                                                    .i = sum_i;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        k += 1;
                    }
                }
            }
        }
        if myid == Host_ID {
            'port_c_scope_13262: {
                iemin = 1 as ::core::ffi::c_int;
                'port_c_scope_13264: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n1 {
                        if *ko.offset(i1 as isize)
                            > CGlobals::ChemP
                                + CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize]
                        {
                            iemin = i1 - 1 as ::core::ffi::c_int;
                            break;
                        } else {
                            i1 += 1;
                        }
                    }
                }
                if iemin < 1 as ::core::ffi::c_int {
                    iemin = 1 as ::core::ffi::c_int;
                }
                iemax = n1;
                'port_c_scope_13267: {
                    i1 = iemin;
                    while i1 <= n1 {
                        if *ko.offset(i1 as isize)
                            > CGlobals::ChemP
                                + CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize]
                        {
                            iemax = i1;
                            break;
                        } else {
                            i1 += 1;
                        }
                    }
                }
                if iemax > n1 {
                    iemax = n1;
                }
            }
        }
        MPI_Bcast(
            &raw mut iemin as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
            Host_ID,
            CGlobals::mpi_comm_level1,
        );
        MPI_Bcast(
            &raw mut iemax as *mut ::core::ffi::c_void,
            1 as ::core::ffi::c_int,
            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
            Host_ID,
            CGlobals::mpi_comm_level1,
        );
        if myid == Host_ID {
            'port_c_scope_13128: {
                fprintf(
                    fp_eig,
                    b"irange      %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    iemin,
                    iemax,
                );
                fprintf(
                    fp_eig,
                    b"<Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
                'port_c_scope_13131: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= 1 as ::core::ffi::c_int {
                        'port_c_scope_13145: {
                            fprintf(
                                fp_eig,
                                b"%d %d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                                0 as ::core::ffi::c_int,
                            );
                            'port_c_scope_13147: {
                                ie = iemin;
                                while ie <= iemax {
                                    'port_c_scope_13160: {
                                        fprintf(
                                            fp_eig,
                                            b"%lf \0" as *const u8 as *const ::core::ffi::c_char,
                                            *ko.offset(ie as isize),
                                        );
                                    }
                                    ie += 1;
                                }
                            }
                            fprintf(fp_eig, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        spin += 1;
                    }
                }
                fprintf(
                    fp_eig,
                    b"Eigenvalues>\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        }
        'port_c_scope_11004: {
            i1 = 0 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_13079: {
                    'port_c_scope_13080: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_13084: {
                                *(*Ctmp.offset(i1 as isize)).offset(j1 as isize) =
                                    (*(*C.offset(i1 as isize)).offset(j1 as isize)).r;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_11005: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_13037: {
                    MPI_Bcast(
                        (*Ctmp.offset(i1 as isize)).offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        2 as ::core::ffi::c_int * n,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        Host_ID,
                        CGlobals::mpi_comm_level1,
                    );
                }
                i1 += 1;
            }
        }
        'port_c_scope_11006: {
            i1 = 0 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_12986: {
                    'port_c_scope_12987: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_12991: {
                                (*(*C.offset(i1 as isize)).offset(j1 as isize)).r =
                                    *(*Ctmp.offset(i1 as isize)).offset(j1 as isize);
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_11007: {
            i1 = 0 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_12935: {
                    'port_c_scope_12936: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_12940: {
                                *(*Ctmp.offset(i1 as isize)).offset(j1 as isize) =
                                    (*(*C.offset(i1 as isize)).offset(j1 as isize)).i;
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_11008: {
            i1 = 1 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_12891: {
                    MPI_Bcast(
                        (*Ctmp.offset(i1 as isize)).offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        2 as ::core::ffi::c_int * n,
                        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                            as MPI_Datatype,
                        Host_ID,
                        CGlobals::mpi_comm_level1,
                    );
                }
                i1 += 1;
            }
        }
        'port_c_scope_11009: {
            i1 = 0 as ::core::ffi::c_int;
            while i1 <= 2 as ::core::ffi::c_int * n {
                'port_c_scope_12840: {
                    'port_c_scope_12841: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_12845: {
                                (*(*C.offset(i1 as isize)).offset(j1 as isize)).i =
                                    *(*Ctmp.offset(i1 as isize)).offset(j1 as isize);
                            }
                            j1 += 1;
                        }
                    }
                }
                i1 += 1;
            }
        }
        'port_c_scope_11010: {
            k = iemin;
            while k <= iemax {
                'port_c_scope_11485: {
                    'port_c_scope_11486: {
                        MA_AN = 1 as ::core::ffi::c_int;
                        while MA_AN <= CGlobals::Matomnum {
                            'port_c_scope_12324: {
                                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                Anum = *MP.offset(GA_AN as isize);
                                'port_c_scope_12329: {
                                    LB_AN = 0 as ::core::ffi::c_int;
                                    while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                        'port_c_scope_12333: {
                                            GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                .offset(LB_AN as isize);
                                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                            tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            Bnum = *MP.offset(GB_AN as isize);
                                            'port_c_scope_12338: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tnoA {
                                                    'port_c_scope_12342: {
                                                        'port_c_scope_12343: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tnoB {
                                                                'port_c_scope_12347: {
                                                                    dum = (*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r + (*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i;
                                                                    *(*(*(*(*CDM.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = dum;
                                                                    dum = (*(*C.offset(
                                                                        (Anum + i + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r + (*(*C.offset(
                                                                        (Anum + i + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i;
                                                                    *(*(*(*(*CDM.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = dum;
                                                                    dum = (*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r + (*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i;
                                                                    *(*(*(*(*CDM.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = dum;
                                                                    dum = -((*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + n) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i - (*(*C.offset(
                                                                        (Anum + i) as isize,
                                                                    ))
                                                                    .offset(k as isize))
                                                                    .i * (*(*C
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                    .offset(k as isize))
                                                                    .r);
                                                                    *(*(*(*(*CDM.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(MA_AN as isize))
                                                                    .offset(LB_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize) = dum;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                        LB_AN += 1;
                                    }
                                }
                            }
                            MA_AN += 1;
                        }
                    }
                    'port_c_scope_11487: {
                        GA_AN = 1 as ::core::ffi::c_int;
                        while GA_AN <= CGlobals::atomnum {
                            'port_c_scope_12221: {
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_12224: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 < tnoA {
                                        'port_c_scope_12228: {
                                            *(*(*SD.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                            *(*(*SD.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                            *(*(*SD.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                            *(*(*SD.offset(3 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                            .offset(i1 as isize) = 0.0f64;
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            GA_AN += 1;
                        }
                    }
                    'port_c_scope_11488: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= 3 as ::core::ffi::c_int {
                            'port_c_scope_12034: {
                                'port_c_scope_12035: {
                                    MA_AN = 1 as ::core::ffi::c_int;
                                    while MA_AN <= CGlobals::Matomnum {
                                        'port_c_scope_12039: {
                                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            'port_c_scope_12043: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 < tnoA {
                                                    'port_c_scope_12047: {
                                                        'port_c_scope_12048: {
                                                            LB_AN = 0 as ::core::ffi::c_int;
                                                            while LB_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(GA_AN as isize)
                                                            {
                                                                'port_c_scope_12052: {
                                                                    GB_AN = *(*CGlobals::natn
                                                                        .offset(GA_AN as isize))
                                                                    .offset(LB_AN as isize);
                                                                    wanB = *CGlobals::WhatSpecies
                                                                        .offset(GB_AN as isize);
                                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                                        .offset(wanB as isize);
                                                                    'port_c_scope_12056: {
                                                                        j1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while j1 < tnoB {
                                                                            'port_c_scope_12060: {
                                                                                *(*(*SD.offset(spin as isize)).offset(GA_AN as isize))
                                                                                    .offset(i1 as isize)
                                                                                    += *(*(*(*(*CDM.offset(spin as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(LB_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(j1 as isize)
                                                                                        * *(*(*(*CntOLP.offset(MA_AN as isize))
                                                                                            .offset(LB_AN as isize))
                                                                                            .offset(i1 as isize))
                                                                                            .offset(j1 as isize);
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                LB_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                        }
                                        MA_AN += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                    'port_c_scope_11489: {
                        MA_AN = 1 as ::core::ffi::c_int;
                        while MA_AN <= CGlobals::Matomnum {
                            'port_c_scope_11773: {
                                GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                theta = *CGlobals::Angle0_Spin.offset(GA_AN as isize);
                                phi = *CGlobals::Angle1_Spin.offset(GA_AN as isize);
                                sit = sin(theta);
                                cot = cos(theta);
                                sip = sin(phi);
                                cop = cos(phi);
                                'port_c_scope_11783: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 < tnoA {
                                        'port_c_scope_11787: {
                                            tmp1 = 0.5f64
                                                * (*(*(*SD
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                                .offset(i1 as isize)
                                                    + *(*(*SD.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(i1 as isize));
                                            tmp2 = 0.5f64
                                                * cot
                                                * (*(*(*SD
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                                .offset(i1 as isize)
                                                    - *(*(*SD.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(i1 as isize));
                                            tmp3 = (*(*(*SD
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(GA_AN as isize))
                                            .offset(i1 as isize)
                                                * cop
                                                - *(*(*SD
                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(GA_AN as isize))
                                                .offset(i1 as isize)
                                                    * sip)
                                                * sit;
                                            *(*SDup.offset(GA_AN as isize)).offset(i1 as isize) =
                                                tmp1 + tmp2 + tmp3;
                                            *(*SDdn.offset(GA_AN as isize)).offset(i1 as isize) =
                                                tmp1 - tmp2 - tmp3;
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            MA_AN += 1;
                        }
                    }
                    i_vec[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
                    i_vec[1 as ::core::ffi::c_int as usize] =
                        i_vec[2 as ::core::ffi::c_int as usize];
                    i_vec[0 as ::core::ffi::c_int as usize] =
                        i_vec[1 as ::core::ffi::c_int as usize];
                    if myid == Host_ID {
                        fwrite(
                            &raw mut i_vec as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                            3 as size_t,
                            fp_ev,
                        );
                    }
                    'port_c_scope_11492: {
                        GA_AN = 1 as ::core::ffi::c_int;
                        while GA_AN <= CGlobals::atomnum {
                            'port_c_scope_11496: {
                                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                ID = *CGlobals::G2ID.offset(GA_AN as isize);
                                if ID == myid {
                                    'port_c_scope_11582: {
                                        'port_c_scope_11583: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < tnoA {
                                                'port_c_scope_11672: {
                                                    *fSD.offset(i1 as isize) = *(*SDup
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize)
                                                        as ::core::ffi::c_float;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        'port_c_scope_11584: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < tnoA {
                                                'port_c_scope_11637: {
                                                    *fSD.offset((tnoA + i1) as isize) = *(*SDdn
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize)
                                                        as ::core::ffi::c_float;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        if myid != Host_ID {
                                            'port_c_scope_11587: {
                                                tag = 999 as ::core::ffi::c_int;
                                                MPI_Isend(
                                                    fSD.offset(0 as ::core::ffi::c_int as isize)
                                                        as *mut ::core::ffi::c_float
                                                        as *const ::core::ffi::c_void,
                                                    2 as ::core::ffi::c_int * tnoA,
                                                    &raw mut CGlobals::ompi_mpi_float
                                                        as *mut ::core::ffi::c_void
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
                                }
                                if myid == Host_ID && ID != Host_ID {
                                    'port_c_scope_11532: {
                                        tag = 999 as ::core::ffi::c_int;
                                        MPI_Recv(
                                            fSD.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_float
                                                as *mut ::core::ffi::c_void,
                                            2 as ::core::ffi::c_int * tnoA,
                                            &raw mut CGlobals::ompi_mpi_float
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                    }
                                }
                                if myid == Host_ID {
                                    fwrite(
                                        fSD as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                                        (2 as ::core::ffi::c_int * tnoA) as size_t,
                                        fp_ev,
                                    );
                                }
                                MPI_Barrier(CGlobals::mpi_comm_level1);
                            }
                            GA_AN += 1;
                        }
                    }
                }
                k += 1;
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_11454: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
            if !fp_ev.is_null() {
                fclose(fp_ev);
            }
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    'port_c_scope_11015: {
        i = 0 as ::core::ffi::c_int;
        while i < i_H[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_11415: {
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11017: {
        i = 0 as ::core::ffi::c_int;
        while i < i_C[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_11381: {
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_11019: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Ctmp[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_11347: {
                free(*Ctmp.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Ctmp as *mut ::core::ffi::c_void);
    'port_c_scope_11021: {
        i = 0 as ::core::ffi::c_int;
        while i < i_CDM[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_11206: {
                'port_c_scope_11207: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_CDM[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_11222: {
                            'port_c_scope_11223: {
                                k = 0 as ::core::ffi::c_int;
                                while k < i_CDM[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_11242: {
                                        'port_c_scope_11243: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < i_CDM[3 as ::core::ffi::c_int as usize] {
                                                'port_c_scope_11267: {
                                                    free(
                                                        *(*(*(*CDM.offset(i as isize))
                                                            .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                l += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CDM.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(*(*CDM.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CDM.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CDM as *mut ::core::ffi::c_void);
    'port_c_scope_11023: {
        i = 0 as ::core::ffi::c_int;
        while i < i_SD[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_11140: {
                'port_c_scope_11141: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_SD[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_11156: {
                            free(*(*SD.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*SD.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SD as *mut ::core::ffi::c_void);
    'port_c_scope_11025: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] {
            'port_c_scope_11107: {
                free(*SDup.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SDup as *mut ::core::ffi::c_void);
    'port_c_scope_11027: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] {
            'port_c_scope_11073: {
                free(*SDdn.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SDdn as *mut ::core::ffi::c_void);
    free(fSD as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn CurrentOpt_Cluster(
    mut n: ::core::ffi::c_int,
    mut H: *mut *mut ::core::ffi::c_double,
    mut Ovlp: *mut *mut ::core::ffi::c_double,
    mut Sinv: *mut *mut ::core::ffi::c_double,
    mut J: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut Anum: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut idim: ::core::ffi::c_int = 0;
    let mut rij: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_rij: ::core::ffi::c_int = 0;
    let mut i_rij: [::core::ffi::c_int; 10] = [0; 10];
    N_rij = 3 as ::core::ffi::c_int;
    i_rij[0 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_rij[1 as ::core::ffi::c_int as usize] = n + 1 as ::core::ffi::c_int;
    i_rij[2 as ::core::ffi::c_int as usize] = n + 1 as ::core::ffi::c_int;
    rij = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_rij,
        &raw mut i_rij as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18267: {
        idim = 0 as ::core::ffi::c_int;
        while idim < 3 as ::core::ffi::c_int {
            'port_c_scope_18730: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18734: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_18738: {
                                *(*(*J.offset(idim as isize)).offset(i as isize))
                                    .offset(j as isize) = 0.0f64;
                                *(*(*rij.offset(idim as isize)).offset(i as isize))
                                    .offset(j as isize) = 0.0f64;
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            idim += 1;
        }
    }
    Anum = 0 as ::core::ffi::c_int;
    'port_c_scope_18269: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_18556: {
                wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_18559: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_18563: {
                            Anum += 1;
                            Bnum = 0 as ::core::ffi::c_int;
                            'port_c_scope_18566: {
                                GB_AN = 1 as ::core::ffi::c_int;
                                while GB_AN <= CGlobals::atomnum {
                                    'port_c_scope_18570: {
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        'port_c_scope_18573: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_18577: {
                                                    Bnum += 1;
                                                    'port_c_scope_18579: {
                                                        idim = 0 as ::core::ffi::c_int;
                                                        while idim < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_18583: {
                                                                *(*(*J.offset(idim as isize))
                                                                    .offset(Anum as isize))
                                                                .offset(Bnum as isize) = 0.5f64
                                                                    * (*(*CGlobals::Gxyz
                                                                        .offset(GA_AN as isize))
                                                                    .offset(
                                                                        (idim + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) + *(*CGlobals::Gxyz
                                                                        .offset(GB_AN as isize))
                                                                    .offset(
                                                                        (idim + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    * *(*Ovlp
                                                                        .offset(Anum as isize))
                                                                    .offset(Bnum as isize);
                                                            }
                                                            idim += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    GB_AN += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    'port_c_scope_18270: {
        idim = 0 as ::core::ffi::c_int;
        while idim < 3 as ::core::ffi::c_int {
            'port_c_scope_18469: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18473: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_18477: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= n {
                                    'port_c_scope_18481: {
                                        *(*(*rij.offset(idim as isize)).offset(i as isize))
                                            .offset(j as isize) += *(*(*J.offset(idim as isize))
                                            .offset(i as isize))
                                        .offset(k as isize)
                                            * *(*Sinv.offset(k as isize)).offset(j as isize);
                                    }
                                    k += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            idim += 1;
        }
    }
    'port_c_scope_18271: {
        idim = 0 as ::core::ffi::c_int;
        while idim < 3 as ::core::ffi::c_int {
            'port_c_scope_18419: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18423: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            *(*(*J.offset(idim as isize)).offset(i as isize)).offset(j as isize) =
                                0.0f64;
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            idim += 1;
        }
    }
    'port_c_scope_18272: {
        idim = 0 as ::core::ffi::c_int;
        while idim < 3 as ::core::ffi::c_int {
            'port_c_scope_18303: {
                i = 1 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_18307: {
                        j = 1 as ::core::ffi::c_int;
                        while j <= n {
                            'port_c_scope_18311: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= n {
                                    *(*(*J.offset(idim as isize)).offset(i as isize))
                                        .offset(j as isize) += *(*H.offset(i as isize))
                                        .offset(k as isize)
                                        * *(*(*rij.offset(idim as isize)).offset(j as isize))
                                            .offset(k as isize)
                                        - *(*(*rij.offset(idim as isize)).offset(i as isize))
                                            .offset(k as isize)
                                            * *(*H.offset(k as isize)).offset(j as isize);
                                    k += 1;
                                }
                            }
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            idim += 1;
        }
    }
    free_multidimarray(
        rij as *mut *mut ::core::ffi::c_void,
        N_rij,
        &raw mut i_rij as *mut ::core::ffi::c_int,
    );
    printf(b"CurrentOpt_Cluster end\n\0" as *const u8 as *const ::core::ffi::c_char);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_byte: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_float: ompi_predefined_datatype_t;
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
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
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
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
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
        pub(super) static mut Ukc: ::core::ffi::c_double;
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
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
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
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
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
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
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
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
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
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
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
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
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
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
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
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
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
