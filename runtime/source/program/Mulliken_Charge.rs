// Original source: source/Mulliken_Charge.c.
// /**********************************************************************
//   Mulliken_Charge.c:
//
//      Mulliken_Charge.c is a subrutine to calculate Mulliken charge.
//
//   Log of Mulliken_Charge.c:
//
//      27/Dec/2002  Released by T.Ozaki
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
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fmod(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    fn xyz2spherical(
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
        xo: ::core::ffi::c_double,
        yo: ::core::ffi::c_double,
        zo: ::core::ffi::c_double,
        S_coordinate: *mut ::core::ffi::c_double,
    );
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
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Send(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const stdout_MulP: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Mulliken_Charge(
    mut mode: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_double {
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gs_AN: ::core::ffi::c_int = 0;
    let mut s_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut MulP: [::core::ffi::c_double; 4] = [0.; 4];
    let mut My_Total_SpinS: ::core::ffi::c_double = 0.;
    let mut MulP_LA: [::core::ffi::c_double; 4] = [0.; 4];
    let mut MulP_LB: [::core::ffi::c_double; 4] = [0.; 4];
    let mut MagML: ::core::ffi::c_double = 0.;
    let mut summx: ::core::ffi::c_double = 0.;
    let mut summy: ::core::ffi::c_double = 0.;
    let mut summz: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut My_Total_SpinSx: ::core::ffi::c_double = 0.;
    let mut My_Total_SpinSy: ::core::ffi::c_double = 0.;
    let mut My_Total_SpinSz: ::core::ffi::c_double = 0.;
    let mut My_Total_OrbitalMoment: ::core::ffi::c_double = 0.;
    let mut My_Total_OrbitalMomentx: ::core::ffi::c_double = 0.;
    let mut My_Total_OrbitalMomenty: ::core::ffi::c_double = 0.;
    let mut My_Total_OrbitalMomentz: ::core::ffi::c_double = 0.;
    let mut sden: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut Total_Mul_up: ::core::ffi::c_double = 0.;
    let mut Total_Mul_dn: ::core::ffi::c_double = 0.;
    let mut Total_Mul: ::core::ffi::c_double = 0.;
    let mut tmpA0: ::core::ffi::c_double = 0.;
    let mut tmpA1: ::core::ffi::c_double = 0.;
    let mut tmpA2: ::core::ffi::c_double = 0.;
    let mut tmpB0: ::core::ffi::c_double = 0.;
    let mut tmpB1: ::core::ffi::c_double = 0.;
    let mut tmpB2: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut theta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut phi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndown: [::core::ffi::c_double; 2] = [0.; 2];
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut my_data: [::core::ffi::c_double; 4] = [0.; 4];
    let mut data: [::core::ffi::c_double; 4] = [0.; 4];
    let mut DecMulP: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut tmp_array0: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum_l: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum_mul: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut file_MC: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".MC\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut fp_MC: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid_original: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid_original);
    TZ = 0.0f64;
    'port_c_scope_10028: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15033: {
                wan1 = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan1 as isize);
            }
            i += 1;
        }
    }
    DecMulP = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10030: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14918: {
                let fresh0 = &raw mut *DecMulP.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14920: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_14924: {
                            let fresh1 =
                                &raw mut *(*DecMulP.offset(spin as isize)).offset(Gc_AN as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_14926: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    *(*(*DecMulP.offset(spin as isize)).offset(Gc_AN as isize))
                                        .offset(i as isize) = 0.0f64;
                                    i += 1;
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
    tmp_array0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                * (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)) as size_t,
        ),
    ) as *mut ::core::ffi::c_double;
    sum_l = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    sum_mul = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    My_Total_SpinS = 0.0f64;
    My_Total_SpinSx = 0.0f64;
    My_Total_SpinSy = 0.0f64;
    My_Total_SpinSz = 0.0f64;
    My_Total_OrbitalMoment = 0.0f64;
    My_Total_OrbitalMomentx = 0.0f64;
    My_Total_OrbitalMomenty = 0.0f64;
    My_Total_OrbitalMomentz = 0.0f64;
    'port_c_scope_10042: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_13739: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                MulP[0 as ::core::ffi::c_int as usize] = 0.0f64;
                MulP[1 as ::core::ffi::c_int as usize] = 0.0f64;
                MulP[2 as ::core::ffi::c_int as usize] = 0.0f64;
                MulP[3 as ::core::ffi::c_int as usize] = 0.0f64;
                if CGlobals::Solver == 4 as ::core::ffi::c_int {
                    'port_c_scope_14699: {
                        'port_c_scope_14700: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_14704: {
                                    'port_c_scope_14705: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_CNO.offset(wan1 as isize) {
                                            'port_c_scope_14709: {
                                                *(*(*DecMulP.offset(spin as isize))
                                                    .offset(Gc_AN as isize))
                                                .offset(i as isize) +=
                                                    *(*(*CGlobals::TRAN_DecMulP
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize);
                                                MulP[spin as usize] +=
                                                    *(*(*CGlobals::TRAN_DecMulP
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(i as isize);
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
                'port_c_scope_13748: {
                    s_AN = 0 as ::core::ffi::c_int;
                    while s_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_14330: {
                            Gs_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(s_AN as isize);
                            wan2 = *CGlobals::WhatSpecies.offset(Gs_AN as isize);
                            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_14335: {
                                    'port_c_scope_14502: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_14506: {
                                                'port_c_scope_14507: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Total_CNO
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_14511: {
                                                            tmp0 = 0.0f64;
                                                            'port_c_scope_14513: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < *CGlobals::Spe_Total_CNO
                                                                    .offset(wan2 as isize)
                                                                {
                                                                    'port_c_scope_14576: {
                                                                        tmp0
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(s_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(s_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            if spin == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_14516: {
                                                                    *(*(*DecMulP
                                                                        .offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize) -= tmp0;
                                                                    MulP[spin as usize] -= tmp0;
                                                                }
                                                            } else {
                                                                'port_c_scope_14517: {
                                                                    *(*(*DecMulP
                                                                        .offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize) += tmp0;
                                                                    MulP[spin as usize] += tmp0;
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
                                'port_c_scope_14336: {
                                    'port_c_scope_14337: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= CGlobals::SpinP_switch {
                                            'port_c_scope_14341: {
                                                'port_c_scope_14342: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Total_CNO
                                                        .offset(wan1 as isize)
                                                    {
                                                        'port_c_scope_14346: {
                                                            tmp0 = 0.0f64;
                                                            'port_c_scope_14348: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < *CGlobals::Spe_Total_CNO
                                                                    .offset(wan2 as isize)
                                                                {
                                                                    'port_c_scope_14412: {
                                                                        tmp0
                                                                            += *(*(*(*(*(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(s_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                * *(*(*(*(*CGlobals::CntOLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(s_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                            if spin == 3 as ::core::ffi::c_int {
                                                                'port_c_scope_14351: {
                                                                    *(*(*DecMulP
                                                                        .offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize) -= tmp0;
                                                                    MulP[spin as usize] -= tmp0;
                                                                }
                                                            } else {
                                                                'port_c_scope_14352: {
                                                                    *(*(*DecMulP
                                                                        .offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize) += tmp0;
                                                                    MulP[spin as usize] += tmp0;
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
                        s_AN += 1;
                    }
                }
                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_14016: {
                        Re11 = MulP[0 as ::core::ffi::c_int as usize];
                        Re22 = MulP[1 as ::core::ffi::c_int as usize];
                        Re12 = MulP[2 as ::core::ffi::c_int as usize];
                        Im12 = MulP[3 as ::core::ffi::c_int as usize];
                        EulerAngle_Spin(
                            1 as ::core::ffi::c_int,
                            Re11,
                            Re22,
                            Re12,
                            Im12,
                            Re12,
                            -Im12,
                            &raw mut Nup as *mut ::core::ffi::c_double,
                            &raw mut Ndown as *mut ::core::ffi::c_double,
                            &raw mut theta as *mut ::core::ffi::c_double,
                            &raw mut phi as *mut ::core::ffi::c_double,
                        );
                        MulP[0 as ::core::ffi::c_int as usize] =
                            Nup[0 as ::core::ffi::c_int as usize];
                        MulP[1 as ::core::ffi::c_int as usize] =
                            Ndown[0 as ::core::ffi::c_int as usize];
                        MulP[2 as ::core::ffi::c_int as usize] =
                            theta[0 as ::core::ffi::c_int as usize];
                        MulP[3 as ::core::ffi::c_int as usize] =
                            phi[0 as ::core::ffi::c_int as usize];
                        'port_c_scope_14026: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Total_CNO.offset(wan1 as isize) {
                                'port_c_scope_14030: {
                                    Re11 = *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize);
                                    Re22 = *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize);
                                    Re12 = *(*(*DecMulP.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize);
                                    Im12 = *(*(*DecMulP.offset(3 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize);
                                    EulerAngle_Spin(
                                        1 as ::core::ffi::c_int,
                                        Re11,
                                        Re22,
                                        Re12,
                                        Im12,
                                        Re12,
                                        -Im12,
                                        &raw mut Nup as *mut ::core::ffi::c_double,
                                        &raw mut Ndown as *mut ::core::ffi::c_double,
                                        &raw mut theta as *mut ::core::ffi::c_double,
                                        &raw mut phi as *mut ::core::ffi::c_double,
                                    );
                                    *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize) = Nup[0 as ::core::ffi::c_int as usize];
                                    *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize) = Ndown[0 as ::core::ffi::c_int as usize];
                                    *(*(*DecMulP.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize) = theta[0 as ::core::ffi::c_int as usize];
                                    *(*(*DecMulP.offset(3 as ::core::ffi::c_int as isize))
                                        .offset(Gc_AN as isize))
                                    .offset(i as isize) = phi[0 as ::core::ffi::c_int as usize];
                                }
                                i += 1;
                            }
                        }
                    }
                }
                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_13902: {
                        *CGlobals::InitN_USpin.offset(Gc_AN as isize) =
                            MulP[0 as ::core::ffi::c_int as usize];
                        *CGlobals::InitN_DSpin.offset(Gc_AN as isize) =
                            MulP[0 as ::core::ffi::c_int as usize];
                    }
                } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_13905: {
                        *CGlobals::InitN_USpin.offset(Gc_AN as isize) =
                            MulP[0 as ::core::ffi::c_int as usize];
                        *CGlobals::InitN_DSpin.offset(Gc_AN as isize) =
                            MulP[1 as ::core::ffi::c_int as usize];
                    }
                } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_13908: {
                        *CGlobals::InitN_USpin.offset(Gc_AN as isize) =
                            MulP[0 as ::core::ffi::c_int as usize];
                        *CGlobals::InitN_DSpin.offset(Gc_AN as isize) =
                            MulP[1 as ::core::ffi::c_int as usize];
                        *CGlobals::Angle0_Spin.offset(Gc_AN as isize) =
                            MulP[2 as ::core::ffi::c_int as usize];
                        *CGlobals::Angle1_Spin.offset(Gc_AN as isize) =
                            MulP[3 as ::core::ffi::c_int as usize];
                    }
                }
                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                    'port_c_scope_13774: {
                        theta[0 as ::core::ffi::c_int as usize] =
                            *CGlobals::Angle0_Spin.offset(Gc_AN as isize);
                        phi[0 as ::core::ffi::c_int as usize] =
                            *CGlobals::Angle1_Spin.offset(Gc_AN as isize);
                        sden = 0.5f64
                            * (*CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize));
                        My_Total_SpinSx += sden
                            * sin(theta[0 as ::core::ffi::c_int as usize])
                            * cos(phi[0 as ::core::ffi::c_int as usize]);
                        My_Total_SpinSy += sden
                            * sin(theta[0 as ::core::ffi::c_int as usize])
                            * sin(phi[0 as ::core::ffi::c_int as usize]);
                        My_Total_SpinSz += sden * cos(theta[0 as ::core::ffi::c_int as usize]);
                    }
                } else {
                    'port_c_scope_13775: {
                        My_Total_SpinS += 0.5f64
                            * (*CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize));
                    }
                }
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_13576: {
            my_data[0 as ::core::ffi::c_int as usize] = My_Total_SpinSx;
            my_data[1 as ::core::ffi::c_int as usize] = My_Total_SpinSy;
            my_data[2 as ::core::ffi::c_int as usize] = My_Total_SpinSz;
            MPI_Allreduce(
                (&raw mut my_data as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                (&raw mut data as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                3 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
            CGlobals::Total_SpinSx = data[0 as ::core::ffi::c_int as usize];
            CGlobals::Total_SpinSy = data[1 as ::core::ffi::c_int as usize];
            CGlobals::Total_SpinSz = data[2 as ::core::ffi::c_int as usize];
            xyz2spherical(
                CGlobals::Total_SpinSx,
                CGlobals::Total_SpinSy,
                CGlobals::Total_SpinSz,
                0.0f64,
                0.0f64,
                0.0f64,
                &raw mut S_coordinate as *mut ::core::ffi::c_double,
            );
            CGlobals::Total_SpinS = S_coordinate[0 as ::core::ffi::c_int as usize];
            CGlobals::Total_SpinAngle0 = S_coordinate[1 as ::core::ffi::c_int as usize];
            CGlobals::Total_SpinAngle1 = S_coordinate[2 as ::core::ffi::c_int as usize];
        }
    } else {
        'port_c_scope_13577: {
            MPI_Allreduce(
                &raw mut My_Total_SpinS as *const ::core::ffi::c_void,
                &raw mut CGlobals::Total_SpinS as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
                CGlobals::mpi_comm_level1,
            );
        }
    }
    'port_c_scope_10044: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_13281: {
                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                if ID != Host_ID {
                    'port_c_scope_13285: {
                        if myid == ID {
                            'port_c_scope_13288: {
                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                    'port_c_scope_13429: {
                                        data[0 as ::core::ffi::c_int as usize] =
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                        data[1 as ::core::ffi::c_int as usize] =
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                        data[2 as ::core::ffi::c_int as usize] =
                                            *CGlobals::Angle0_Spin.offset(Gc_AN as isize);
                                        data[3 as ::core::ffi::c_int as usize] =
                                            *CGlobals::Angle1_Spin.offset(Gc_AN as isize);
                                        MPI_Send(
                                            (&raw mut data as *mut ::core::ffi::c_double)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            4 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                } else {
                                    'port_c_scope_13430: {
                                        data[0 as ::core::ffi::c_int as usize] =
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                        data[1 as ::core::ffi::c_int as usize] =
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                        MPI_Send(
                                            (&raw mut data as *mut ::core::ffi::c_double)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            2 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                }
                            }
                        } else if myid == Host_ID {
                            'port_c_scope_13291: {
                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                    'port_c_scope_13294: {
                                        MPI_Recv(
                                            (&raw mut data as *mut ::core::ffi::c_double)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            4 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *CGlobals::InitN_USpin.offset(Gc_AN as isize) =
                                            data[0 as ::core::ffi::c_int as usize];
                                        *CGlobals::InitN_DSpin.offset(Gc_AN as isize) =
                                            data[1 as ::core::ffi::c_int as usize];
                                        *CGlobals::Angle0_Spin.offset(Gc_AN as isize) =
                                            data[2 as ::core::ffi::c_int as usize];
                                        *CGlobals::Angle1_Spin.offset(Gc_AN as isize) =
                                            data[3 as ::core::ffi::c_int as usize];
                                    }
                                } else {
                                    'port_c_scope_13295: {
                                        MPI_Recv(
                                            (&raw mut data as *mut ::core::ffi::c_double)
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            2 as ::core::ffi::c_int,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *CGlobals::InitN_USpin.offset(Gc_AN as isize) =
                                            data[0 as ::core::ffi::c_int as usize];
                                        *CGlobals::InitN_DSpin.offset(Gc_AN as isize) =
                                            data[1 as ::core::ffi::c_int as usize];
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Gc_AN += 1;
        }
    }
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_13004: {
            'port_c_scope_13005: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_13009: {
                        ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                        if ID != Host_ID {
                            'port_c_scope_13013: {
                                if myid == ID {
                                    'port_c_scope_13016: {
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13151: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin
                                                < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_13180: {
                                                    wan1 = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    'port_c_scope_13182: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(wan1 as isize)
                                                        {
                                                            'port_c_scope_13186: {
                                                                *tmp_array0.offset(num as isize) =
                                                                    *(*(*DecMulP
                                                                        .offset(spin as isize))
                                                                    .offset(Gc_AN as isize))
                                                                    .offset(i as isize);
                                                                num += 1;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                spin += 1;
                                            }
                                        }
                                        MPI_Send(
                                            tmp_array0.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            num,
                                            &raw mut CGlobals::ompi_mpi_double
                                                as *mut ::core::ffi::c_void
                                                as MPI_Datatype,
                                            Host_ID,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                        );
                                    }
                                } else if myid == Host_ID {
                                    'port_c_scope_13019: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        num = (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                            * *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                        MPI_Recv(
                                            tmp_array0.offset(0 as ::core::ffi::c_int as isize)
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
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_13024: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin
                                                < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_13028: {
                                                    wan1 = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    'port_c_scope_13030: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(wan1 as isize)
                                                        {
                                                            'port_c_scope_13034: {
                                                                *(*(*DecMulP
                                                                    .offset(spin as isize))
                                                                .offset(Gc_AN as isize))
                                                                .offset(i as isize) = *tmp_array0
                                                                    .offset(num as isize);
                                                                num += 1;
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
                        }
                    }
                    Gc_AN += 1;
                }
            }
        }
    }
    if myid_original == Host_ID
        && stdout_MulP != 0
        && strcasecmp(mode, b"stdout\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12297: {
            Total_Mul_up = 0.0f64;
            Total_Mul_dn = 0.0f64;
            'port_c_scope_12300: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_12376: {
                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                            'port_c_scope_12380: {
                                Total_Mul_up += *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                Total_Mul_dn += *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                    && Gc_AN <= 20 as ::core::ffi::c_int
                                    && 1 as ::core::ffi::c_int <= CGlobals::level_stdout
                                {
                                    'port_c_scope_12891: {
                                        printf(
                                            b" %4d %4s  MulP %8.4f%8.4f sum %8.4f\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                + *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                        );
                                    }
                                }
                            }
                        } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                            'port_c_scope_12383: {
                                Total_Mul_up += *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                Total_Mul_dn += *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                    && Gc_AN <= 20 as ::core::ffi::c_int
                                    && CGlobals::level_stdout <= 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_12802: {
                                        printf(
                                            b" %4d %4s  MulP %8.4f %8.4f sum %8.4f diff %8.4f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                + *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                        );
                                    }
                                }
                            }
                        } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                            'port_c_scope_12386: {
                                sden = *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                    - *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                theta[0 as ::core::ffi::c_int as usize] =
                                    *CGlobals::Angle0_Spin.offset(Gc_AN as isize);
                                phi[0 as ::core::ffi::c_int as usize] =
                                    *CGlobals::Angle1_Spin.offset(Gc_AN as isize);
                                x = sden
                                    * sin(theta[0 as ::core::ffi::c_int as usize])
                                    * cos(phi[0 as ::core::ffi::c_int as usize]);
                                y = sden
                                    * sin(theta[0 as ::core::ffi::c_int as usize])
                                    * sin(phi[0 as ::core::ffi::c_int as usize]);
                                z = sden * cos(theta[0 as ::core::ffi::c_int as usize]);
                                MagML = *CGlobals::OrbitalMoment.offset(Gc_AN as isize);
                                theta[0 as ::core::ffi::c_int as usize] =
                                    *CGlobals::Angle0_Orbital.offset(Gc_AN as isize);
                                phi[0 as ::core::ffi::c_int as usize] =
                                    *CGlobals::Angle1_Orbital.offset(Gc_AN as isize);
                                x += MagML
                                    * sin(theta[0 as ::core::ffi::c_int as usize])
                                    * cos(phi[0 as ::core::ffi::c_int as usize]);
                                y += MagML
                                    * sin(theta[0 as ::core::ffi::c_int as usize])
                                    * sin(phi[0 as ::core::ffi::c_int as usize]);
                                z += MagML * cos(theta[0 as ::core::ffi::c_int as usize]);
                                xyz2spherical(
                                    x,
                                    y,
                                    z,
                                    0.0f64,
                                    0.0f64,
                                    0.0f64,
                                    &raw mut S_coordinate as *mut ::core::ffi::c_double,
                                );
                                Total_Mul_up += *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                Total_Mul_dn += *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                    && Gc_AN <= 20 as ::core::ffi::c_int
                                    && CGlobals::level_stdout <= 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_12404: {
                                        printf(
                                            b" %4d %4s  MulP%5.2f%5.2f sum %5.2f diff %5.2f (%6.2f %6.2f)  Ml %4.2f (%6.2f %6.2f)  Ml+s %4.2f (%6.2f %6.2f)\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                + *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            fmod(
                                                *CGlobals::Angle0_Spin.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                            fmod(
                                                *CGlobals::Angle1_Spin.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                            *CGlobals::OrbitalMoment.offset(Gc_AN as isize),
                                            fmod(
                                                *CGlobals::Angle0_Orbital.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                            fmod(
                                                *CGlobals::Angle1_Orbital.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                            S_coordinate[0 as ::core::ffi::c_int as usize],
                                            fmod(
                                                S_coordinate[1 as ::core::ffi::c_int as usize] / PI
                                                    * 180.0f64,
                                                360.0f64,
                                            ),
                                            fmod(
                                                S_coordinate[2 as ::core::ffi::c_int as usize] / PI
                                                    * 180.0f64,
                                                360.0f64,
                                            ),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    Gc_AN += 1;
                }
            }
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (20 as ::core::ffi::c_int) < CGlobals::atomnum
                && CGlobals::level_stdout <= 1 as ::core::ffi::c_int
            {
                'port_c_scope_12345: {
                    printf(b"     ..........\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(b"     ......\n\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
            if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
            {
                'port_c_scope_12312: {
                    printf(
                        b" Sum of MulP: up   =%12.5f down          =%12.5f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        Total_Mul_up,
                        Total_Mul_dn,
                    );
                    printf(
                        b"              total=%12.5f ideal(neutral)=%12.5f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        Total_Mul_up + Total_Mul_dn,
                        TZ,
                    );
                }
            }
            Total_Mul = Total_Mul_up + Total_Mul_dn;
        }
    }
    MPI_Bcast(
        &raw mut Total_Mul_up as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    MPI_Bcast(
        &raw mut Total_Mul_dn as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    MPI_Bcast(
        &raw mut Total_Mul as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        Host_ID,
        CGlobals::mpi_comm_level1,
    );
    CGlobals::rediagonalize_flag_overlap_matrix = 0 as ::core::ffi::c_int;
    if CGlobals::Solver != 4 as ::core::ffi::c_int
        && strcasecmp(mode, b"stdout\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12126: {
            let mut tmp_flag: ::core::ffi::c_int = 0;
            let mut Dnum: ::core::ffi::c_double = 0.;
            Dnum = TZ - Total_Mul - CGlobals::system_charge;
            if 1.0e-8f64 < fabs(Dnum) {
                'port_c_scope_12132: {
                    if CGlobals::dste_flag == 2 as ::core::ffi::c_int {
                        tmp_flag = 3 as ::core::ffi::c_int;
                    } else if CGlobals::dste_flag == 3 as ::core::ffi::c_int {
                        tmp_flag = 1 as ::core::ffi::c_int;
                    } else if CGlobals::dste_flag == 1 as ::core::ffi::c_int {
                        tmp_flag = 0 as ::core::ffi::c_int;
                    } else if CGlobals::dste_flag == 0 as ::core::ffi::c_int {
                        'port_c_scope_12179: {
                            tmp_flag = 2 as ::core::ffi::c_int;
                            CGlobals::rediagonalize_flag_overlap_matrix_ELPA1 =
                                1 as ::core::ffi::c_int;
                        }
                    }
                    CGlobals::dste_flag = tmp_flag;
                    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                        && (1 as ::core::ffi::c_int) < CGlobals::level_stdout
                    {
                        'port_c_scope_12141: {
                            printf(
                                b"Eigensolver changed Dnum=%18.15f dste_flag=%2d rediagonalize_flag_overlap_matrix_ELPA1=%2d\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                Dnum,
                                CGlobals::dste_flag,
                                CGlobals::rediagonalize_flag_overlap_matrix_ELPA1,
                            );
                        }
                    }
                    CGlobals::rediagonalize_flag_overlap_matrix = 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    if strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12063: {
            MPI_Bcast(
                CGlobals::InitN_USpin.offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                CGlobals::atomnum + 1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
            MPI_Bcast(
                CGlobals::InitN_DSpin.offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                CGlobals::atomnum + 1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
                Host_ID,
                CGlobals::mpi_comm_level1,
            );
        }
    }
    if myid == Host_ID
        && strcasecmp(mode, b"write\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10177: {
            Total_Mul_up = 0.0f64;
            Total_Mul_dn = 0.0f64;
            sprintf(
                &raw mut file_MC as *mut ::core::ffi::c_char,
                b"%s%s.MC\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_MC = fopen(
                &raw mut file_MC as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp_MC.is_null() {
                'port_c_scope_10183: {
                    setvbuf(
                        fp_MC,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        _IOFBF,
                        fp_bsize as size_t,
                    );
                    fprintf(fp_MC, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_MC,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_MC,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_MC,
                        b"                   Mulliken populations                    \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_MC,
                        b"***********************************************************\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_MC,
                        b"***********************************************************\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_11585: {
                            fprintf(
                                fp_MC,
                                b"   Total spin moment (muB)  %12.9f   Angles (Deg) %12.9f  %12.9f\n\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                2.0f64 * CGlobals::Total_SpinS,
                                fmod(CGlobals::Total_SpinAngle0 / PI * 180.0f64, 360.0f64),
                                fmod(
                                    CGlobals::Total_SpinAngle1 / PI * 180.0f64,
                                    360 as ::core::ffi::c_int as ::core::ffi::c_double,
                                ),
                            );
                            fprintf(
                                fp_MC,
                                b"               Up       Down      Sum      Diff        theta      phi\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_11746: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_11785: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_MC,
                                            b" %4d %4s  %8.5f %8.5f  %8.5f  %8.5f  %10.5f %10.5f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                + *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            fmod(
                                                *CGlobals::Angle0_Spin.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                            fmod(
                                                *CGlobals::Angle1_Spin.offset(Gc_AN as isize) / PI * 180.0f64,
                                                360.0f64,
                                            ),
                                        );
                                        Total_Mul_up +=
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                        Total_Mul_dn +=
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fprintf(fp_MC, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_MC,
                                b" Sum of MulP: up   =%12.5f down          =%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Total_Mul_up,
                                Total_Mul_dn,
                            );
                            fprintf(
                                fp_MC,
                                b"              total=%12.5f ideal(neutral)=%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Total_Mul_up + Total_Mul_dn,
                                TZ,
                            );
                        }
                    } else {
                        'port_c_scope_11586: {
                            fprintf(
                                fp_MC,
                                b"  Total spin moment (muB)  %12.9f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                2.0f64 * CGlobals::Total_SpinS,
                            );
                            fprintf(
                                fp_MC,
                                b"                    Up spin      Down spin     Sum           Diff\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            'port_c_scope_11589: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_11633: {
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        fprintf(
                                            fp_MC,
                                            b"   %4d %4s     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                + *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize)
                                                - *CGlobals::InitN_DSpin.offset(Gc_AN as isize),
                                        );
                                        Total_Mul_up +=
                                            *CGlobals::InitN_USpin.offset(Gc_AN as isize);
                                        Total_Mul_dn +=
                                            *CGlobals::InitN_DSpin.offset(Gc_AN as isize);
                                    }
                                    Gc_AN += 1;
                                }
                            }
                            fprintf(fp_MC, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            fprintf(
                                fp_MC,
                                b" Sum of MulP: up   =%12.5f down          =%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Total_Mul_up,
                                Total_Mul_dn,
                            );
                            fprintf(
                                fp_MC,
                                b"              total=%12.5f ideal(neutral)=%12.5f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Total_Mul_up + Total_Mul_dn,
                                TZ,
                            );
                        }
                    }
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
                    fprintf(
                        fp_MC,
                        b"\n\n  Decomposed Mulliken populations\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_10227: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_10239: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                    || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_11223: {
                                        fprintf(
                                            fp_MC,
                                            b"\n %4d %4s          Up spin      Down spin     Sum           Diff\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_MC,
                                            b"            multiple\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                } else {
                                    'port_c_scope_11224: {
                                        fprintf(
                                            fp_MC,
                                            b"\n %4d %4s          Up spin      Down spin     Sum           Diff           Angles(Deg)\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            *CGlobals::SpeName.offset(wan1 as isize),
                                        );
                                        fprintf(
                                            fp_MC,
                                            b"            multiple\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_10243: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Supported_MaxL {
                                        'port_c_scope_10247: {
                                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                                'port_c_scope_11160: {
                                                    *sum_l
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0.0f64;
                                                }
                                            } else if CGlobals::SpinP_switch
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_11163: {
                                                    *sum_l
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0.0f64;
                                                    *sum_l
                                                        .offset(1 as ::core::ffi::c_int as isize) =
                                                        0.0f64;
                                                }
                                            } else if CGlobals::SpinP_switch
                                                == 3 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_11166: {
                                                    *sum_l
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0.0f64;
                                                    *sum_l
                                                        .offset(1 as ::core::ffi::c_int as isize) =
                                                        0.0f64;
                                                }
                                            }
                                            'port_c_scope_10249: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l as isize)
                                                {
                                                    'port_c_scope_10409: {
                                                        if CGlobals::SpinP_switch
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_11092: {
                                                                *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                            }
                                                        } else if CGlobals::SpinP_switch
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_11095: {
                                                                *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                                *sum_mul.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                            }
                                                        } else if CGlobals::SpinP_switch
                                                            == 3 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_11098: {
                                                                *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                                *sum_mul.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = 0.0f64;
                                                            }
                                                        }
                                                        'port_c_scope_10411: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < 2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_10608: {
                                                                    if CGlobals::SpinP_switch
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10615: {
                                                                            fprintf(
                                                                                fp_MC,
                                                                                b"  %s%2d   %12.9f %12.9f  %12.9f  %12.9f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                Name_Angular[l as usize][m as usize],
                                                                                mul,
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    + *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    - *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                            );
                                                                            *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                                += *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize);
                                                                        }
                                                                    } else if CGlobals::SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10618: {
                                                                            fprintf(
                                                                                fp_MC,
                                                                                b"  %s%2d   %12.9f %12.9f  %12.9f  %12.9f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                Name_Angular[l as usize][m as usize],
                                                                                mul,
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    + *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    - *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                            );
                                                                            *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                                += *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize);
                                                                            *sum_mul.offset(1 as ::core::ffi::c_int as isize)
                                                                                += *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize);
                                                                        }
                                                                    } else if CGlobals::SpinP_switch
                                                                        == 3 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_10621: {
                                                                            fprintf(
                                                                                fp_MC,
                                                                                b"  %s%2d   %12.9f %12.9f  %12.9f  %12.9f  %9.4f %9.4f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                Name_Angular[l as usize][m as usize],
                                                                                mul,
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    + *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                                *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize)
                                                                                    - *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize),
                                                                                fmod(
                                                                                    *(*(*DecMulP.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize) / PI * 180.0f64,
                                                                                    360.0f64,
                                                                                ),
                                                                                fmod(
                                                                                    *(*(*DecMulP.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(Gc_AN as isize))
                                                                                        .offset(num as isize) / PI * 180.0f64,
                                                                                    360.0f64,
                                                                                ),
                                                                            );
                                                                            *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                                += *(*(*DecMulP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize);
                                                                            *sum_mul.offset(1 as ::core::ffi::c_int as isize)
                                                                                += *(*(*DecMulP.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Gc_AN as isize))
                                                                                    .offset(num as isize);
                                                                        }
                                                                    }
                                                                    num += 1;
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                        if CGlobals::SpinP_switch
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_10414: {
                                                                fprintf(
                                                                    fp_MC,
                                                                    b"   sum over m     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        + *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        - *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                );
                                                                *sum_l.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            }
                                                        } else if CGlobals::SpinP_switch
                                                            == 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_10417: {
                                                                fprintf(
                                                                    fp_MC,
                                                                    b"   sum over m     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        + *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        - *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                );
                                                                *sum_l.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                *sum_l.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *sum_mul.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            }
                                                        } else if CGlobals::SpinP_switch
                                                            == 3 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_10420: {
                                                                fprintf(
                                                                    fp_MC,
                                                                    b"   sum over m     %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        + *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                    *sum_mul.offset(0 as ::core::ffi::c_int as isize)
                                                                        - *sum_mul.offset(1 as ::core::ffi::c_int as isize),
                                                                );
                                                                *sum_l.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *sum_mul.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                *sum_l.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) += *sum_mul.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            }
                                                        }
                                                    }
                                                    mul += 1;
                                                }
                                            }
                                            if *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                .offset(l as isize)
                                                != 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_10252: {
                                                    if CGlobals::SpinP_switch
                                                        == 0 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_10255: {
                                                            fprintf(
                                                                fp_MC,
                                                                b"   sum over m+mul %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    + *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    - *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                            );
                                                        }
                                                    } else if CGlobals::SpinP_switch
                                                        == 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_10258: {
                                                            fprintf(
                                                                fp_MC,
                                                                b"   sum over m+mul %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    + *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    - *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                            );
                                                        }
                                                    } else if CGlobals::SpinP_switch
                                                        == 3 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_10261: {
                                                            fprintf(
                                                                fp_MC,
                                                                b"   sum over m+mul %12.9f %12.9f  %12.9f  %12.9f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    + *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                                *sum_l.offset(0 as ::core::ffi::c_int as isize)
                                                                    - *sum_l.offset(1 as ::core::ffi::c_int as isize),
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            Gc_AN += 1;
                        }
                    }
                    fclose(fp_MC);
                }
            } else {
                'port_c_scope_10184: {
                    printf(
                        b"Failure of saving the MC file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    'port_c_scope_10054: {
        spin = 0 as ::core::ffi::c_int;
        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_10123: {
                'port_c_scope_10124: {
                    Gc_AN = 0 as ::core::ffi::c_int;
                    while Gc_AN <= CGlobals::atomnum {
                        'port_c_scope_10140: {
                            free(*(*DecMulP.offset(spin as isize)).offset(Gc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Gc_AN += 1;
                    }
                }
                free(*DecMulP.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(DecMulP as *mut ::core::ffi::c_void);
    free(tmp_array0 as *mut ::core::ffi::c_void);
    free(sum_l as *mut ::core::ffi::c_void);
    free(sum_mul as *mut ::core::ffi::c_void);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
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
        pub(super) static mut Uele: ::core::ffi::c_double;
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
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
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
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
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
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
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
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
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
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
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
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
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
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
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
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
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
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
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
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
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
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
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
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut ON2_zp_f: *mut dcomplex;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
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
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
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
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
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
