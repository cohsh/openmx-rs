// Original source: source/Initial_CntCoes2.c.
// /**********************************************************************
//   Initial_CntCoes.c:
//
//      Initial_CntCoes.c is a subroutine to prepare initial contraction
//      coefficients for the orbital optimization method.
//
//   Log of Initial_CntCoes.c:
//
//      22/Nov/2001  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Eigen_lapack(
        a: *mut *mut ::core::ffi::c_double,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
    );
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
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
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;

#[no_mangle]
pub unsafe extern "C" fn Initial_CntCoes2(
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut Second_switch: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut q0: ::core::ffi::c_int = 0;
    let mut al0: ::core::ffi::c_int = 0;
    let mut al1: ::core::ffi::c_int = 0;
    let mut pmax: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut Mul1: ::core::ffi::c_int = 0;
    let mut deg_on: ::core::ffi::c_int = 0;
    let mut deg_num: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut p0: ::core::ffi::c_int = 0;
    let mut Np: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut im: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_int = 0;
    let mut nu: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut maxp: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Beta0: ::core::ffi::c_double = 0.;
    let mut scaleF: ::core::ffi::c_double = 0.;
    let mut maxc: ::core::ffi::c_double = 0.;
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koSys: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Hks: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut abs_sum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut jun: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ponu: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut Max0: ::core::ffi::c_double = 0.;
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut fugou: ::core::ffi::c_double = 0.;
    let mut MaxV: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut LChemP_MAX: ::core::ffi::c_double = 0.;
    let mut LChemP_MIN: ::core::ffi::c_double = 0.;
    let mut LChemP: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut dege: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_index: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut tmp_index1: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut tmp_index2: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut Tmp_CntCoes: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Check_ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Weight_ko: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut CntCoes_Spe: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut My_CntCoes_Spe: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut InProd: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Snd_CntCoes_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_CntCoes_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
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
    dtime(&raw mut TStime);
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    tmp_index = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10025: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_19814: {
                let fresh0 = &raw mut *tmp_index.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    tmp_index1 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_10027: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_19713: {
                let fresh1 = &raw mut *tmp_index1.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_19715: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_19719: {
                            let fresh2 =
                                &raw mut *(*tmp_index1.offset(i as isize)).offset(j as isize);
                            *fresh2 = malloc(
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
    tmp_index2 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_10029: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_19612: {
                let fresh3 = &raw mut *tmp_index2.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_19614: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_19618: {
                            let fresh4 =
                                &raw mut *(*tmp_index2.offset(i as isize)).offset(j as isize);
                            *fresh4 = malloc(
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
    Tmp_CntCoes = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Check_ko = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10032: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_19536: {
                let fresh5 = &raw mut *Check_ko.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    Weight_ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_double;
    Snd_CntCoes_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_CntCoes_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Num_Procs as size_t),
    ) as *mut ::core::ffi::c_int;
    if firsttime != 0 {
        'port_c_scope_19268: {
            PrintMemory(
                b"Initial_CntCoes: tmp_index\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(
                        (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as usize,
                    ) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Initial_CntCoes: tmp_index1\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(
                        (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as usize,
                    ) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Initial_CntCoes: tmp_index2\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                    .wrapping_mul(
                        (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_mul(CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as usize)
                    .wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as usize,
                    ) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            PrintMemory(
                b"Initial_CntCoes: Check_ko\0" as *const u8 as *const ::core::ffi::c_char
                    as *mut ::core::ffi::c_char,
                (::core::mem::size_of::<::core::ffi::c_double>() as usize)
                    .wrapping_mul(
                        (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as usize,
                    )
                    .wrapping_mul(
                        (2 as ::core::ffi::c_int
                            * (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int)
                            + 1 as ::core::ffi::c_int) as usize,
                    ) as ::core::ffi::c_long,
                ::core::ptr::null_mut::<::core::ffi::c_char>(),
            );
            firsttime = 0 as ::core::ffi::c_int;
        }
    }
    'port_c_scope_10041: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_18951: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_18956: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_19045: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_19056: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_19092: {
                                            'port_c_scope_19093: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_19097: {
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
                                                        'port_c_scope_19102: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_19106: {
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
                                        spin += 1;
                                    }
                                }
                                *Snd_H_Size.offset(IDS as isize) = size1;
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
                            'port_c_scope_19046: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_18995: {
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
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_18996: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_18957: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10043: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_18385: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_18390: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_18669: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_18673: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_18704: {
                                            'port_c_scope_18705: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_18709: {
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
                                                        'port_c_scope_18714: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_18718: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_NO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_18722: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_18726: {
                                                                                'port_c_scope_18727: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_18731: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*nh
                                                                                                .offset(spin as isize))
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
                                        spin += 1;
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
                            'port_c_scope_18419: {
                                size2 = *Rcv_H_Size.offset(IDR as isize);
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
                                'port_c_scope_18424: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_18435: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_18437: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_18441: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_18446: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_18450: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_NO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_18454: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_18458: {
                                                                                'port_c_scope_18459: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_18463: {
                                                                                            *(*(*(*(*nh.offset(spin as isize)).offset(Mc_AN as isize))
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
                                        spin += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_18395: {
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
    'port_c_scope_10044: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_18079: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_18084: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_18173: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_18184: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_18220: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            'port_c_scope_18225: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_18229: {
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
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_18174: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_18123: {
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
                                *Rcv_S_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_18124: {
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_18085: {
                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10046: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_17535: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_17540: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_17811: {
                                size1 = *Snd_S_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_17815: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_17846: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            'port_c_scope_17851: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_17855: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_17859: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_17863: {
                                                                    'port_c_scope_17864: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_17868: {
                                                                                *tmp_array.offset(num as isize) = *(*(*(*(*OLP
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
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
                            'port_c_scope_17569: {
                                size2 = *Rcv_S_Size.offset(IDR as isize);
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
                                Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                    - 1 as ::core::ffi::c_int;
                                'port_c_scope_17575: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize) {
                                        'port_c_scope_17586: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            'port_c_scope_17591: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_17595: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_17599: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_17603: {
                                                                    'port_c_scope_17604: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_17608: {
                                                                                *(*(*(*(*OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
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
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_17545: {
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
    Second_switch = 1 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[4 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::Simple_InitCnt[5 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    'port_c_scope_10054: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17334: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_17337: {
                    al = 0 as ::core::ffi::c_int;
                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                        'port_c_scope_17418: {
                            'port_c_scope_17419: {
                                p = 0 as ::core::ffi::c_int;
                                while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                    .offset(al as isize)
                                {
                                    'port_c_scope_17423: {
                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                            .offset(al as isize))
                                        .offset(p as isize) = 0.0f64;
                                    }
                                    p += 1;
                                }
                            }
                        }
                        al += 1;
                    }
                }
                al = -(1 as ::core::ffi::c_int);
                'port_c_scope_17339: {
                    L0 = 0 as ::core::ffi::c_int;
                    while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                        'port_c_scope_17343: {
                            'port_c_scope_17344: {
                                Mul0 = 0 as ::core::ffi::c_int;
                                while Mul0
                                    < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                        .offset(L0 as isize)
                                {
                                    'port_c_scope_17348: {
                                        'port_c_scope_17349: {
                                            M0 = 0 as ::core::ffi::c_int;
                                            while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                'port_c_scope_17353: {
                                                    al += 1;
                                                    *(*(*CGlobals::CntCoes
                                                        .offset(Mc_AN as isize))
                                                    .offset(al as isize))
                                                    .offset(Mul0 as isize) = 1.0f64;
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
    if !(CGlobals::SICnt_switch == 2 as ::core::ffi::c_int) {
        'port_c_scope_10056: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_13342: {
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    if *CGlobals::FNAN.offset(Gc_AN as isize) < 30 as ::core::ffi::c_int {
                        scaleF = 1.6f64;
                    } else if *CGlobals::FNAN.offset(Gc_AN as isize) < 40 as ::core::ffi::c_int {
                        scaleF = 1.4f64;
                    } else if *CGlobals::FNAN.offset(Gc_AN as isize) < 50 as ::core::ffi::c_int {
                        scaleF = 1.2f64;
                    } else {
                        scaleF = 1.0f64;
                    }
                    rc1 = scaleF * *CGlobals::Spe_Atom_Cut1.offset(wan as isize);
                    Anum = 1 as ::core::ffi::c_int;
                    TZ = 0.0f64;
                    'port_c_scope_13349: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                            'port_c_scope_17158: {
                                if *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(i as isize)
                                    <= rc1
                                {
                                    'port_c_scope_17161: {
                                        *MP.offset(i as isize) = Anum;
                                        Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(i as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                        Anum = Anum + *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                        TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wanA as isize);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    NUM = Anum - 1 as ::core::ffi::c_int;
                    n2 = NUM + 3 as ::core::ffi::c_int;
                    koSys = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    ko = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    abs_sum = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    M1 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    dege = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    C0 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    S = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    Hks = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    D = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    C = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    B = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_13363: {
                        i = 0 as ::core::ffi::c_int;
                        while i < n2 {
                            'port_c_scope_16933: {
                                let fresh6 = &raw mut *S.offset(i as isize);
                                *fresh6 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                let fresh7 = &raw mut *Hks.offset(i as isize);
                                *fresh7 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                let fresh8 = &raw mut *D.offset(i as isize);
                                *fresh8 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                let fresh9 = &raw mut *C.offset(i as isize);
                                *fresh9 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                let fresh10 = &raw mut *B.offset(i as isize);
                                *fresh10 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            i += 1;
                        }
                    }
                    jun = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    ponu = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    InProd = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(n2 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_13367: {
                        i = 0 as ::core::ffi::c_int;
                        while i < n2 {
                            'port_c_scope_16872: {
                                let fresh11 = &raw mut *InProd.offset(i as isize);
                                *fresh11 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(n2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            i += 1;
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_16853: {
                            printf(
                                b"<Initial_CntCoes> Mc_AN=%2d Gc_AN=%2d  NUM=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Mc_AN,
                                Gc_AN,
                                NUM,
                            );
                        }
                    }
                    'port_c_scope_13369: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                            'port_c_scope_16446: {
                                if *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(i as isize)
                                    <= rc1
                                {
                                    'port_c_scope_16449: {
                                        ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(i as isize);
                                        im = *CGlobals::S_G2M.offset(ig as isize);
                                        ian =
                                            *CGlobals::Spe_Total_NO
                                                .offset(*CGlobals::WhatSpecies.offset(ig as isize)
                                                    as isize);
                                        Anum = *MP.offset(i as isize);
                                        'port_c_scope_16454: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_16458: {
                                                    if *(*CGlobals::Dis.offset(Gc_AN as isize))
                                                        .offset(j as isize)
                                                        <= rc1
                                                    {
                                                        'port_c_scope_16461: {
                                                            kl = *(*(*CGlobals::RMI1
                                                                .offset(Mc_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize);
                                                            jg = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(j as isize);
                                                            jan = *CGlobals::Spe_Total_NO.offset(
                                                                *CGlobals::WhatSpecies
                                                                    .offset(jg as isize)
                                                                    as isize,
                                                            );
                                                            Bnum = *MP.offset(j as isize);
                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                'port_c_scope_16468: {
                                                                    'port_c_scope_16537: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < ian {
                                                                            'port_c_scope_16541: {
                                                                                'port_c_scope_16542: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n < jan {
                                                                                        'port_c_scope_16546: {
                                                                                            *(*S.offset((Anum + m) as isize))
                                                                                                .offset((Bnum + n) as isize) = *(*(*(*(*OLP
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(im as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(n as isize);
                                                                                            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                                                                                                *(*Hks.offset((Anum + m) as isize))
                                                                                                    .offset((Bnum + n) as isize) = *(*(*(*(*nh
                                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                                    .offset(im as isize))
                                                                                                    .offset(kl as isize))
                                                                                                    .offset(m as isize))
                                                                                                    .offset(n as isize);
                                                                                            } else {
                                                                                                *(*Hks.offset((Anum + m) as isize))
                                                                                                    .offset((Bnum + n) as isize) = 0.5f64
                                                                                                    * (*(*(*(*(*nh.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(im as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(n as isize)
                                                                                                        + *(*(*(*(*nh.offset(1 as ::core::ffi::c_int as isize))
                                                                                                            .offset(im as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset(n as isize));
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
                                                            } else {
                                                                'port_c_scope_16469: {
                                                                    'port_c_scope_16470: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < ian {
                                                                            'port_c_scope_16474: {
                                                                                'port_c_scope_16475: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n < jan {
                                                                                        'port_c_scope_16479: {
                                                                                            *(*S.offset((Anum + m) as isize))
                                                                                                .offset((Bnum + n) as isize) = 0.0f64;
                                                                                            *(*Hks.offset((Anum + m) as isize))
                                                                                                .offset((Bnum + n) as isize) = 0.0f64;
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
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_16306: {
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            printf(
                                b"overlap matrix Gc_AN=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Gc_AN,
                            );
                            'port_c_scope_16309: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_16383: {
                                        'port_c_scope_16384: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM {
                                                'port_c_scope_16394: {
                                                    printf(
                                                        b"%6.3f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*S.offset(i1 as isize))
                                                            .offset(j1 as isize),
                                                    );
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i1 += 1;
                                }
                            }
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            printf(
                                b"hamiltonian matrix Gc_AN=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                Gc_AN,
                            );
                            'port_c_scope_16312: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_16322: {
                                        'port_c_scope_16323: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM {
                                                'port_c_scope_16333: {
                                                    printf(
                                                        b"%6.3f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*Hks.offset(i1 as isize))
                                                            .offset(j1 as isize),
                                                    );
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i1 += 1;
                                }
                            }
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                    }
                    Eigen_lapack(S, koSys, NUM, NUM);
                    'port_c_scope_13372: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= NUM {
                            'port_c_scope_16246: {
                                if *koSys.offset(l as isize) < 0.0f64 {
                                    'port_c_scope_16249: {
                                        *koSys.offset(l as isize) = 1.0e-7f64;
                                        if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                            'port_c_scope_16253: {
                                                printf(
                                                    b"<Init_CntCoes>  Negative EV of OLP %2d %15.12f\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    l,
                                                    *koSys.offset(l as isize),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            l += 1;
                        }
                    }
                    'port_c_scope_13373: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= NUM {
                            'port_c_scope_16216: {
                                *M1.offset(l as isize) = 1.0f64 / sqrt(*koSys.offset(l as isize));
                            }
                            l += 1;
                        }
                    }
                    'port_c_scope_13374: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_16136: {
                                'port_c_scope_16137: {
                                    j1 = i1 + 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_16141: {
                                            tmp0 = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                            tmp1 = *(*S.offset(j1 as isize)).offset(i1 as isize);
                                            *(*S.offset(j1 as isize)).offset(i1 as isize) = tmp0;
                                            *(*S.offset(i1 as isize)).offset(j1 as isize) = tmp1;
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_13375: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_16042: {
                                'port_c_scope_16043: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_16047: {
                                            sum = 0.0f64;
                                            tmp0 = *M1.offset(j1 as isize);
                                            'port_c_scope_16050: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= NUM {
                                                    'port_c_scope_16067: {
                                                        sum = sum
                                                            + *(*Hks.offset(i1 as isize))
                                                                .offset(l as isize)
                                                                * *(*S.offset(j1 as isize))
                                                                    .offset(l as isize)
                                                                * tmp0;
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            *(*C.offset(j1 as isize)).offset(i1 as isize) = sum;
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_13376: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_15948: {
                                'port_c_scope_15949: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_15953: {
                                            sum = 0.0f64;
                                            tmp0 = *M1.offset(i1 as isize);
                                            'port_c_scope_15956: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= NUM {
                                                    'port_c_scope_15973: {
                                                        sum = sum
                                                            + tmp0
                                                                * *(*S.offset(i1 as isize))
                                                                    .offset(l as isize)
                                                                * *(*C.offset(j1 as isize))
                                                                    .offset(l as isize);
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            *(*B.offset(i1 as isize)).offset(j1 as isize) = sum;
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_13377: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_15902: {
                                'port_c_scope_15903: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_15907: {
                                            *(*D.offset(i1 as isize)).offset(j1 as isize) =
                                                *(*B.offset(i1 as isize)).offset(j1 as isize);
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    Eigen_lapack(D, koSys, NUM, NUM);
                    'port_c_scope_13379: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_15854: {
                                'port_c_scope_15855: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_15859: {
                                            *(*C.offset(i1 as isize)).offset(j1 as isize) = 0.0f64;
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_13380: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= NUM {
                            'port_c_scope_15722: {
                                'port_c_scope_15723: {
                                    j1 = i1 + 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_15727: {
                                            tmp0 = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                            tmp1 = *(*S.offset(j1 as isize)).offset(i1 as isize);
                                            *(*S.offset(j1 as isize)).offset(i1 as isize) = tmp0;
                                            *(*S.offset(i1 as isize)).offset(j1 as isize) = tmp1;
                                            tmp0 = *(*D.offset(i1 as isize)).offset(j1 as isize);
                                            tmp1 = *(*D.offset(j1 as isize)).offset(i1 as isize);
                                            *(*D.offset(j1 as isize)).offset(i1 as isize) = tmp0;
                                            *(*D.offset(i1 as isize)).offset(j1 as isize) = tmp1;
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
                        while i1 <= NUM {
                            'port_c_scope_15633: {
                                'port_c_scope_15634: {
                                    j1 = 1 as ::core::ffi::c_int;
                                    while j1 <= NUM {
                                        'port_c_scope_15638: {
                                            sum = 0.0f64;
                                            'port_c_scope_15640: {
                                                l = 1 as ::core::ffi::c_int;
                                                while l <= NUM {
                                                    'port_c_scope_15657: {
                                                        sum = sum
                                                            + *(*S.offset(i1 as isize))
                                                                .offset(l as isize)
                                                                * *M1.offset(l as isize)
                                                                * *(*D.offset(j1 as isize))
                                                                    .offset(l as isize);
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            *(*C.offset(i1 as isize)).offset(j1 as isize) = sum;
                                        }
                                        j1 += 1;
                                    }
                                }
                            }
                            i1 += 1;
                        }
                    }
                    po = 0 as ::core::ffi::c_int;
                    LChemP_MAX = 10.0f64;
                    LChemP_MIN = -10.0f64;
                    Beta0 = 1.0f64 / (kB * 1500.0f64 / eV2Hartree);
                    loop {
                        'port_c_scope_15478: {
                            LChemP = 0.50f64 * (LChemP_MAX + LChemP_MIN);
                            Num_State = 0.0f64;
                            'port_c_scope_15485: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_15529: {
                                        x = (*koSys.offset(i1 as isize) - LChemP) * Beta0;
                                        if x <= -30.0f64 {
                                            x = -30.0f64;
                                        }
                                        if 30.0f64 <= x {
                                            x = 30.0f64;
                                        }
                                        FermiF = 2.0f64 / (1.0f64 + exp(x));
                                        Num_State = Num_State + FermiF;
                                    }
                                    i1 += 1;
                                }
                            }
                            Dnum = TZ - Num_State;
                            if 0.0f64 <= Dnum {
                                LChemP_MIN = LChemP;
                            } else {
                                LChemP_MAX = LChemP;
                            }
                            if fabs(Dnum) < 0.000000000001f64 {
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                        if !(po == 0 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_15395: {
                            'port_c_scope_15396: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_15400: {
                                        x = (*koSys.offset(i1 as isize) - LChemP) * Beta0;
                                        if x <= -30.0f64 {
                                            x = -30.0f64;
                                        }
                                        if 30.0f64 <= x {
                                            x = 30.0f64;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        printf(
                                            b"<Init_CntCoes>  %2d  eigenvalue=%15.12f  FermiF=%15.12f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            i1,
                                            *koSys.offset(i1 as isize),
                                            FermiF,
                                        );
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_15326: {
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            printf(
                                b"first C Gc_AN=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                            );
                            'port_c_scope_15329: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= NUM {
                                    'port_c_scope_15333: {
                                        'port_c_scope_15334: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM {
                                                'port_c_scope_15344: {
                                                    printf(
                                                        b"%10.6f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*C.offset(i1 as isize))
                                                            .offset(j1 as isize),
                                                    );
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_15313: {
                            printf(
                                b"<Init_CntCoes>  LChemP=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                LChemP,
                            );
                        }
                    }
                    al = -(1 as ::core::ffi::c_int);
                    'port_c_scope_13391: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                            'port_c_scope_15239: {
                                'port_c_scope_15240: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_15244: {
                                            'port_c_scope_15245: {
                                                M0 = 0 as ::core::ffi::c_int;
                                                while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                    'port_c_scope_15249: {
                                                        al += 1;
                                                        *(*(*tmp_index1.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize) = al;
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
                    al = -(1 as ::core::ffi::c_int);
                    'port_c_scope_13393: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                            'port_c_scope_15163: {
                                'port_c_scope_15164: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_15168: {
                                            'port_c_scope_15169: {
                                                M0 = 0 as ::core::ffi::c_int;
                                                while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                    'port_c_scope_15173: {
                                                        al += 1;
                                                        *(*(*tmp_index2.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize) = al;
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
                    'port_c_scope_13394: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                            'port_c_scope_13675: {
                                'port_c_scope_13676: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_15094: {
                                            'port_c_scope_15095: {
                                                Mul1 = 0 as ::core::ffi::c_int;
                                                while Mul1
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_15099: {
                                                        *(*Hks.offset(
                                                            (Mul0 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(
                                                            (Mul1 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = 0.0f64;
                                                    }
                                                    Mul1 += 1;
                                                }
                                            }
                                        }
                                        Mul0 += 1;
                                    }
                                }
                                'port_c_scope_13677: {
                                    M0 = 0 as ::core::ffi::c_int;
                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                        'port_c_scope_14803: {
                                            'port_c_scope_14804: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_15007: {
                                                        i = *(*(*tmp_index1.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize);
                                                        'port_c_scope_15009: {
                                                            mu = 1 as ::core::ffi::c_int;
                                                            while mu <= NUM {
                                                                'port_c_scope_15013: {
                                                                    *(*InProd
                                                                        .offset(mu as isize))
                                                                    .offset(Mul0 as isize) = *(*C
                                                                        .offset(
                                                                        (*MP.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ) + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(mu as isize);
                                                                }
                                                                mu += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                            'port_c_scope_14805: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_14809: {
                                                        'port_c_scope_14810: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_14855: {
                                                                    sum = 0.0f64;
                                                                    'port_c_scope_14857: {
                                                                        mu =
                                                                            1 as ::core::ffi::c_int;
                                                                        while mu <= NUM {
                                                                            'port_c_scope_14878: {
                                                                                x = (*koSys
                                                                                    .offset(
                                                                                        mu as isize,
                                                                                    )
                                                                                    - LChemP)
                                                                                    * Beta0;
                                                                                if x <= -30.0f64 {
                                                                                    x = -30.0f64;
                                                                                }
                                                                                if 30.0f64 <= x {
                                                                                    x = 30.0f64;
                                                                                }
                                                                                FermiF = 1.0f64
                                                                                    / (1.0f64
                                                                                        + exp(x));
                                                                                sum
                                                                                    += FermiF
                                                                                        * *(*InProd.offset(mu as isize)).offset(Mul0 as isize)
                                                                                        * *(*InProd.offset(mu as isize)).offset(Mul1 as isize);
                                                                            }
                                                                            mu += 1;
                                                                        }
                                                                    }
                                                                    *(*Hks.offset(
                                                                        (Mul0 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        (Mul1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) -= sum;
                                                                }
                                                                Mul1 += 1;
                                                            }
                                                        }
                                                        tmp0 = (*(*CGlobals::Spe_Num_Basis
                                                            .offset(wan as isize))
                                                        .offset(L0 as isize)
                                                            - Mul0)
                                                            as ::core::ffi::c_double;
                                                        *(*Hks.offset(
                                                            (Mul0 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(
                                                            (Mul0 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) += -1.0e-9f64 * tmp0 * tmp0;
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        M0 += 1;
                                    }
                                }
                                'port_c_scope_13678: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_14730: {
                                            'port_c_scope_14731: {
                                                Mul1 = 0 as ::core::ffi::c_int;
                                                while Mul1
                                                    < *(*CGlobals::Spe_Num_Basis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_14751: {
                                                        *(*S.offset(
                                                            (Mul0 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ))
                                                        .offset(
                                                            (Mul1 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) = 0.0f64;
                                                    }
                                                    Mul1 += 1;
                                                }
                                            }
                                            *(*S.offset(
                                                (Mul0 + 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset((Mul0 + 1 as ::core::ffi::c_int) as isize) =
                                                1.0f64;
                                        }
                                        Mul0 += 1;
                                    }
                                }
                                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_14644: {
                                        printf(
                                            b"<Hks Gc_AN=%2d L0=%2d>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            L0,
                                        );
                                        'port_c_scope_14646: {
                                            Mul0 = 0 as ::core::ffi::c_int;
                                            while Mul0
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                    .offset(L0 as isize)
                                            {
                                                'port_c_scope_14650: {
                                                    'port_c_scope_14651: {
                                                        Mul1 = 0 as ::core::ffi::c_int;
                                                        while Mul1
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_14661: {
                                                                printf(
                                                                    b"%15.10f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    *(*Hks.offset((Mul0 + 1 as ::core::ffi::c_int) as isize))
                                                                        .offset((Mul1 + 1 as ::core::ffi::c_int) as isize),
                                                                );
                                                            }
                                                            Mul1 += 1;
                                                        }
                                                    }
                                                    printf(
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                                Mul0 += 1;
                                            }
                                        }
                                    }
                                }
                                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_14561: {
                                        printf(
                                            b"<S Gc_AN=%2d L0=%2d>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            L0,
                                        );
                                        'port_c_scope_14563: {
                                            Mul0 = 0 as ::core::ffi::c_int;
                                            while Mul0
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                    .offset(L0 as isize)
                                            {
                                                'port_c_scope_14567: {
                                                    'port_c_scope_14568: {
                                                        Mul1 = 0 as ::core::ffi::c_int;
                                                        while Mul1
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_14578: {
                                                                printf(
                                                                    b"%15.10f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    *(*S.offset((Mul0 + 1 as ::core::ffi::c_int) as isize))
                                                                        .offset((Mul1 + 1 as ::core::ffi::c_int) as isize),
                                                                );
                                                            }
                                                            Mul1 += 1;
                                                        }
                                                    }
                                                    printf(
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                                Mul0 += 1;
                                            }
                                        }
                                    }
                                }
                                Np = *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                    .offset(L0 as isize);
                                Eigen_lapack(S, ko, Np, Np);
                                'port_c_scope_13683: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= Np {
                                        'port_c_scope_14510: {
                                            *M1.offset(l as isize) =
                                                1.0f64 / sqrt(*ko.offset(l as isize));
                                        }
                                        l += 1;
                                    }
                                }
                                'port_c_scope_13684: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= Np {
                                        'port_c_scope_14421: {
                                            'port_c_scope_14422: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= Np {
                                                    'port_c_scope_14426: {
                                                        sum = 0.0f64;
                                                        'port_c_scope_14428: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= Np {
                                                                'port_c_scope_14445: {
                                                                    sum = sum
                                                                        + *(*Hks
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize)
                                                                            * *(*S.offset(
                                                                                l as isize,
                                                                            ))
                                                                            .offset(j1 as isize)
                                                                            * *M1.offset(
                                                                                j1 as isize,
                                                                            );
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        *(*C.offset(i1 as isize))
                                                            .offset(j1 as isize) = sum;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_13685: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= Np {
                                        'port_c_scope_14332: {
                                            'port_c_scope_14333: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= Np {
                                                    'port_c_scope_14337: {
                                                        sum = 0.0f64;
                                                        'port_c_scope_14339: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= Np {
                                                                'port_c_scope_14356: {
                                                                    sum = sum
                                                                        + *M1.offset(i1 as isize)
                                                                            * *(*S.offset(
                                                                                l as isize,
                                                                            ))
                                                                            .offset(i1 as isize)
                                                                            * *(*C.offset(
                                                                                l as isize,
                                                                            ))
                                                                            .offset(j1 as isize);
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        *(*B.offset(i1 as isize))
                                                            .offset(j1 as isize) = sum;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_13686: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= Np {
                                        'port_c_scope_14286: {
                                            'port_c_scope_14287: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= Np {
                                                    'port_c_scope_14291: {
                                                        *(*D.offset(i1 as isize))
                                                            .offset(j1 as isize) = *(*B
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
                                Eigen_lapack(D, ko, Np, Np);
                                'port_c_scope_13688: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= Np {
                                        'port_c_scope_14230: {
                                            'port_c_scope_14231: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= Np {
                                                    'port_c_scope_14235: {
                                                        *(*C.offset(i1 as isize))
                                                            .offset(j1 as isize) = 0.0f64;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_13689: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= Np {
                                        'port_c_scope_14137: {
                                            'port_c_scope_14138: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= Np {
                                                    'port_c_scope_14142: {
                                                        sum = 0.0f64;
                                                        'port_c_scope_14144: {
                                                            l = 1 as ::core::ffi::c_int;
                                                            while l <= Np {
                                                                'port_c_scope_14163: {
                                                                    sum = sum
                                                                        + *(*S.offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                            * *M1
                                                                                .offset(l as isize)
                                                                            * *(*D.offset(
                                                                                l as isize,
                                                                            ))
                                                                            .offset(j1 as isize);
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                        *(*C.offset(i1 as isize))
                                                            .offset(j1 as isize) = sum;
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_14000: {
                                        printf(
                                            b"<Eigenvalues Gc_AN=%2d L0=%2d>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            L0,
                                        );
                                        'port_c_scope_14002: {
                                            Mul0 = 0 as ::core::ffi::c_int;
                                            while Mul0
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                    .offset(L0 as isize)
                                            {
                                                'port_c_scope_14087: {
                                                    printf(
                                                        b"Mul=%2d ko=%15.12f\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        Mul0,
                                                        *ko.offset(
                                                            (Mul0 + 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ),
                                                    );
                                                }
                                                Mul0 += 1;
                                            }
                                        }
                                        printf(
                                            b"<C Gc_AN=%2d L0=%2d>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            Gc_AN,
                                            L0,
                                        );
                                        'port_c_scope_14004: {
                                            Mul0 = 0 as ::core::ffi::c_int;
                                            while Mul0
                                                < *(*CGlobals::Spe_Num_Basis.offset(wan as isize))
                                                    .offset(L0 as isize)
                                            {
                                                'port_c_scope_14008: {
                                                    'port_c_scope_14009: {
                                                        Mul1 = 0 as ::core::ffi::c_int;
                                                        while Mul1
                                                            < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                        {
                                                            'port_c_scope_14020: {
                                                                printf(
                                                                    b"%15.10f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                    *(*C.offset((Mul0 + 1 as ::core::ffi::c_int) as isize))
                                                                        .offset((Mul1 + 1 as ::core::ffi::c_int) as isize),
                                                                );
                                                            }
                                                            Mul1 += 1;
                                                        }
                                                    }
                                                    printf(
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                                Mul0 += 1;
                                            }
                                        }
                                    }
                                }
                                'port_c_scope_13691: {
                                    M0 = 0 as ::core::ffi::c_int;
                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                        'port_c_scope_13695: {
                                            'port_c_scope_13696: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_13700: {
                                                        al = *(*(*tmp_index2.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize);
                                                        if CGlobals::SCnt_switch
                                                            == 1 as ::core::ffi::c_int
                                                            && Mul0
                                                                == *(*CGlobals::Spe_Num_CBasis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                                    - 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_13837: {
                                                                'port_c_scope_13890: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                    {
                                                                        'port_c_scope_13894: {
                                                                            *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                .offset(p as isize) = *(*C
                                                                                .offset((p + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize);
                                                                        }
                                                                        p += 1;
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            'port_c_scope_13838: {
                                                                'port_c_scope_13839: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                    {
                                                                        'port_c_scope_13843: {
                                                                            *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                .offset(p as isize) = *(*C
                                                                                .offset((p + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset((Mul0 + 1 as ::core::ffi::c_int) as isize);
                                                                        }
                                                                        p += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        maxc = -1.0e+10f64;
                                                        'port_c_scope_13704: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_13767: {
                                                                    if maxc < fabs(
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al as isize))
                                                                        .offset(p as isize),
                                                                    ) {
                                                                        'port_c_scope_13770: {
                                                                            maxc = fabs(
                                                                                *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                    .offset(p as isize),
                                                                            );
                                                                            maxp = p;
                                                                        }
                                                                    }
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                        tmp0 = sgn(*(*(*CGlobals::CntCoes
                                                            .offset(Mc_AN as isize))
                                                        .offset(al as isize))
                                                        .offset(maxp as isize));
                                                        'port_c_scope_13706: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p < *(*CGlobals::Spe_Num_Basis
                                                                .offset(wan as isize))
                                                            .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_13710: {
                                                                    *(*(*CGlobals::CntCoes
                                                                        .offset(
                                                                            Mc_AN as isize,
                                                                        ))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize) *= tmp0;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        M0 += 1;
                                    }
                                }
                            }
                            L0 += 1;
                        }
                    }
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_13602: {
                            'port_c_scope_13603: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_13607: {
                                        'port_c_scope_13608: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_13612: {
                                                    printf(
                                                        b"A Init_CntCoes Mc_AN=%2d Gc_AN=%2d al=%2d p=%2d  %15.12f\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        Mc_AN,
                                                        Gc_AN,
                                                        al,
                                                        p,
                                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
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
                    'port_c_scope_13396: {
                        i = 0 as ::core::ffi::c_int;
                        while i < n2 {
                            'port_c_scope_13581: {
                                free(*InProd.offset(i as isize) as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(InProd as *mut ::core::ffi::c_void);
                    free(koSys as *mut ::core::ffi::c_void);
                    free(ko as *mut ::core::ffi::c_void);
                    free(abs_sum as *mut ::core::ffi::c_void);
                    free(M1 as *mut ::core::ffi::c_void);
                    free(dege as *mut ::core::ffi::c_void);
                    free(jun as *mut ::core::ffi::c_void);
                    free(ponu as *mut ::core::ffi::c_void);
                    free(C0 as *mut ::core::ffi::c_void);
                    'port_c_scope_13406: {
                        i = 0 as ::core::ffi::c_int;
                        while i < n2 {
                            'port_c_scope_13450: {
                                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
                                free(*Hks.offset(i as isize) as *mut ::core::ffi::c_void);
                                free(*D.offset(i as isize) as *mut ::core::ffi::c_void);
                                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
                                free(*B.offset(i as isize) as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(S as *mut ::core::ffi::c_void);
                    free(Hks as *mut ::core::ffi::c_void);
                    free(D as *mut ::core::ffi::c_void);
                    free(C as *mut ::core::ffi::c_void);
                    free(B as *mut ::core::ffi::c_void);
                }
                Mc_AN += 1;
            }
        }
        if CGlobals::SCnt_switch == 1 as ::core::ffi::c_int {
            'port_c_scope_13172: {
                'port_c_scope_13173: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_13177: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            al = -(1 as ::core::ffi::c_int);
                            'port_c_scope_13181: {
                                L0 = 0 as ::core::ffi::c_int;
                                while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                                    'port_c_scope_13185: {
                                        'port_c_scope_13186: {
                                            Mul0 = 0 as ::core::ffi::c_int;
                                            while Mul0
                                                < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                                    .offset(L0 as isize)
                                            {
                                                'port_c_scope_13190: {
                                                    'port_c_scope_13191: {
                                                        M0 = 0 as ::core::ffi::c_int;
                                                        while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                            'port_c_scope_13195: {
                                                                al += 1;
                                                                if Mul0
                                                                    != *(*CGlobals::Spe_Num_CBasis
                                                                        .offset(wan as isize))
                                                                    .offset(L0 as isize)
                                                                        - 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13199: {
                                                                        'port_c_scope_13200: {
                                                                            p = 0 as ::core::ffi::c_int;
                                                                            while p
                                                                                < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                    .offset(al as isize)
                                                                            {
                                                                                'port_c_scope_13220: {
                                                                                    *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
                                                                                        .offset(p as isize) = 0.0f64;
                                                                                }
                                                                                p += 1;
                                                                            }
                                                                        }
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al as isize))
                                                                        .offset(Mul0 as isize) =
                                                                            1.0f64;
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
        if CGlobals::ACnt_switch == 1 as ::core::ffi::c_int {
            'port_c_scope_12427: {
                My_CntCoes_Spe = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_12429: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::SpeciesNum {
                        'port_c_scope_13087: {
                            let fresh12 = &raw mut *My_CntCoes_Spe.offset(i as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_13089: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_13093: {
                                        let fresh13 = &raw mut *(*My_CntCoes_Spe
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh13 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    CGlobals::List_YOUSO
                                                        [24 as ::core::ffi::c_int as usize]
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                CntCoes_Spe = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::SpeciesNum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_12431: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::SpeciesNum {
                        'port_c_scope_13003: {
                            let fresh14 = &raw mut *CntCoes_Spe.offset(i as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_13005: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_13009: {
                                        let fresh15 = &raw mut *(*CntCoes_Spe.offset(i as isize))
                                            .offset(j as isize);
                                        *fresh15 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    CGlobals::List_YOUSO
                                                        [24 as ::core::ffi::c_int as usize]
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_12432: {
                    wan = 0 as ::core::ffi::c_int;
                    while wan < CGlobals::SpeciesNum {
                        'port_c_scope_12943: {
                            'port_c_scope_12944: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_12948: {
                                        'port_c_scope_12949: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::List_YOUSO
                                                [24 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_12953: {
                                                    *(*(*My_CntCoes_Spe.offset(wan as isize))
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
                'port_c_scope_12433: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_12846: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            'port_c_scope_12849: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_12853: {
                                        'port_c_scope_12854: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_12858: {
                                                    *(*(*My_CntCoes_Spe.offset(wan as isize))
                                                        .offset(al as isize))
                                                    .offset(p as isize) += *(*(*CGlobals::CntCoes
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
                'port_c_scope_12434: {
                    wan = 0 as ::core::ffi::c_int;
                    while wan < CGlobals::SpeciesNum {
                        'port_c_scope_12742: {
                            'port_c_scope_12743: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_12747: {
                                        'port_c_scope_12748: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_12752: {
                                                    MPI_Allreduce(
                                                        (*(*My_CntCoes_Spe.offset(wan as isize))
                                                            .offset(al as isize))
                                                        .offset(p as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *const ::core::ffi::c_void,
                                                        (*(*CntCoes_Spe.offset(wan as isize))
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
                'port_c_scope_12435: {
                    wan = 0 as ::core::ffi::c_int;
                    while wan < CGlobals::SpeciesNum {
                        'port_c_scope_12663: {
                            'port_c_scope_12664: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_12668: {
                                        'port_c_scope_12669: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_12673: {
                                                    *(*(*CGlobals::CntCoes_Species
                                                        .offset(wan as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) = *(*(*CntCoes_Spe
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
                'port_c_scope_12436: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_12566: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            'port_c_scope_12569: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_12573: {
                                        'port_c_scope_12574: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_12578: {
                                                    *(*(*CGlobals::CntCoes
                                                        .offset(Mc_AN as isize))
                                                    .offset(al as isize))
                                                    .offset(p as isize) = *(*(*CntCoes_Spe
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
                'port_c_scope_12437: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::SpeciesNum {
                        'port_c_scope_12512: {
                            'port_c_scope_12513: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_12528: {
                                        free(
                                            *(*My_CntCoes_Spe.offset(i as isize)).offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*My_CntCoes_Spe.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(My_CntCoes_Spe as *mut ::core::ffi::c_void);
                'port_c_scope_12439: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= CGlobals::SpeciesNum {
                        'port_c_scope_12451: {
                            'port_c_scope_12452: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_12467: {
                                        free(*(*CntCoes_Spe.offset(i as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    j += 1;
                                }
                            }
                            free(*CntCoes_Spe.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(CntCoes_Spe as *mut ::core::ffi::c_void);
            }
        }
        'port_c_scope_10059: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_11625: {
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    al = -(1 as ::core::ffi::c_int);
                    'port_c_scope_11629: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                            'port_c_scope_12329: {
                                'port_c_scope_12330: {
                                    Mul0 = 0 as ::core::ffi::c_int;
                                    while Mul0
                                        < *(*CGlobals::Spe_Num_CBasis.offset(wan as isize))
                                            .offset(L0 as isize)
                                    {
                                        'port_c_scope_12334: {
                                            'port_c_scope_12335: {
                                                M0 = 0 as ::core::ffi::c_int;
                                                while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                    'port_c_scope_12339: {
                                                        al += 1;
                                                        *(*(*tmp_index2.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize) = al;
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
                    'port_c_scope_11630: {
                        L0 = 0 as ::core::ffi::c_int;
                        while L0 <= *CGlobals::Spe_MaxL_Basis.offset(wan as isize) {
                            'port_c_scope_11634: {
                                'port_c_scope_11635: {
                                    M0 = 0 as ::core::ffi::c_int;
                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                        'port_c_scope_11639: {
                                            'port_c_scope_11640: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_12135: {
                                                        al0 = *(*(*tmp_index2.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize);
                                                        'port_c_scope_12137: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1
                                                                < *(*CGlobals::Spe_Num_CBasis
                                                                    .offset(wan as isize))
                                                                .offset(L0 as isize)
                                                            {
                                                                'port_c_scope_12141: {
                                                                    al1 = *(*(*tmp_index2
                                                                        .offset(L0 as isize))
                                                                    .offset(Mul1 as isize))
                                                                    .offset(M0 as isize);
                                                                    if Mul1 != Mul0 {
                                                                        'port_c_scope_12145: {
                                                                            tmp0 = *(*(*CGlobals::CntCoes
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(al0 as isize))
                                                                            .offset(Mul0 as isize);
                                                                            tmp1 = *(*(*CGlobals::CntCoes
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(al1 as isize))
                                                                            .offset(Mul0 as isize);
                                                                            'port_c_scope_12148: {
                                                                                p = 0 as ::core::ffi::c_int;
                                                                                while p
                                                                                    < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                                                                        .offset(al0 as isize)
                                                                                {
                                                                                    'port_c_scope_12152: {
                                                                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                            .offset(p as isize)
                                                                                            -= *(*(*CGlobals::CntCoes.offset(Mc_AN as isize))
                                                                                                .offset(al0 as isize))
                                                                                                .offset(p as isize) / tmp0 * tmp1;
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                Mul1 += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                            'port_c_scope_11641: {
                                                Mul0 = 0 as ::core::ffi::c_int;
                                                while Mul0
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan as isize))
                                                    .offset(L0 as isize)
                                                {
                                                    'port_c_scope_11645: {
                                                        al0 = *(*(*tmp_index2.offset(L0 as isize))
                                                            .offset(Mul0 as isize))
                                                        .offset(M0 as isize);
                                                        'port_c_scope_11647: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                            {
                                                                'port_c_scope_12075: {
                                                                    *Tmp_CntCoes
                                                                        .offset(p as isize) =
                                                                        0.0f64;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                        'port_c_scope_11648: {
                                                            Mul1 = 0 as ::core::ffi::c_int;
                                                            while Mul1 < Mul0 {
                                                                'port_c_scope_11929: {
                                                                    al1 = *(*(*tmp_index2
                                                                        .offset(L0 as isize))
                                                                    .offset(Mul1 as isize))
                                                                    .offset(M0 as isize);
                                                                    sum = 0.0f64;
                                                                    'port_c_scope_11932: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al0 as isize)
                                                                        {
                                                                            'port_c_scope_11989: {
                                                                                sum = sum
                                                                                    + *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al0 as isize))
                                                                                        .offset(p as isize)
                                                                                        * *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                            .offset(p as isize);
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_11933: {
                                                                        p = 0 as ::core::ffi::c_int;
                                                                        while p
                                                                            < *(*CGlobals::Spe_Specified_Num
                                                                                .offset(
                                                                                    wan as isize,
                                                                                ))
                                                                            .offset(al0 as isize)
                                                                        {
                                                                            'port_c_scope_11937: {
                                                                                *Tmp_CntCoes.offset(p as isize) = *Tmp_CntCoes
                                                                                    .offset(p as isize)
                                                                                    + sum
                                                                                        * *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al1 as isize))
                                                                                            .offset(p as isize);
                                                                            }
                                                                            p += 1;
                                                                        }
                                                                    }
                                                                }
                                                                Mul1 += 1;
                                                            }
                                                        }
                                                        'port_c_scope_11649: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                            {
                                                                'port_c_scope_11873: {
                                                                    *(*(*CGlobals::CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al0 as isize))
                                                                    .offset(p as isize) =
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize)
                                                                            - *Tmp_CntCoes
                                                                                .offset(p as isize);
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                        sum = 0.0f64;
                                                        Max0 = -100.0f64;
                                                        pmax = 0 as ::core::ffi::c_int;
                                                        'port_c_scope_11653: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                            {
                                                                'port_c_scope_11760: {
                                                                    sum = sum
                                                                        + *(*(*CGlobals::CntCoes.offset(
                                                                            Mc_AN as isize,
                                                                        ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize)
                                                                            * *(*(*CGlobals::CntCoes
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(al0 as isize))
                                                                            .offset(p as isize);
                                                                    if Max0 < fabs(
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize),
                                                                    ) {
                                                                        'port_c_scope_11764: {
                                                                            Max0 = fabs(
                                                                                *(*(*CGlobals::CntCoes
                                                                                    .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    al0 as isize,
                                                                                ))
                                                                                .offset(p as isize),
                                                                            );
                                                                            pmax = p;
                                                                        }
                                                                    }
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                        if fabs(sum) < 1.0e-11f64 {
                                                            tmp0 = 0.0f64;
                                                        } else {
                                                            tmp0 = 1.0f64 / sqrt(sum);
                                                        }
                                                        tmp1 = sgn(*(*(*CGlobals::CntCoes
                                                            .offset(Mc_AN as isize))
                                                        .offset(al0 as isize))
                                                        .offset(pmax as isize));
                                                        'port_c_scope_11656: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al0 as isize)
                                                            {
                                                                'port_c_scope_11660: {
                                                                    *(*(*CGlobals::CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al0 as isize))
                                                                    .offset(p as isize) = tmp0
                                                                        * tmp1
                                                                        * *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al0 as isize))
                                                                        .offset(p as isize);
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    Mul0 += 1;
                                                }
                                            }
                                        }
                                        M0 += 1;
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
        'port_c_scope_10060: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_11294: {
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    'port_c_scope_11297: {
                        al = 0 as ::core::ffi::c_int;
                        while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                            'port_c_scope_11375: {
                                sum = 0.0f64;
                                'port_c_scope_11377: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                        .offset(al as isize)
                                    {
                                        'port_c_scope_11446: {
                                            p0 = *(*(*CGlobals::Spe_Trans_Orbital
                                                .offset(wan as isize))
                                            .offset(al as isize))
                                            .offset(p as isize);
                                            'port_c_scope_11448: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_11452: {
                                                        q0 = *(*(*CGlobals::Spe_Trans_Orbital
                                                            .offset(wan as isize))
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
                                                        sum = sum
                                                            + tmp0
                                                                * *(*(*(*(*OLP.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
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
                                'port_c_scope_11379: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < *(*CGlobals::Spe_Specified_Num.offset(wan as isize))
                                        .offset(al as isize)
                                    {
                                        'port_c_scope_11383: {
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
                    if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_11300: {
                            'port_c_scope_11301: {
                                al = 0 as ::core::ffi::c_int;
                                while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                    'port_c_scope_11305: {
                                        'port_c_scope_11306: {
                                            p = 0 as ::core::ffi::c_int;
                                            while p < *(*CGlobals::Spe_Specified_Num
                                                .offset(wan as isize))
                                            .offset(al as isize)
                                            {
                                                'port_c_scope_11310: {
                                                    printf(
                                                        b"B Init_CntCoes Mc_AN=%2d Gc_AN=%2d al=%2d p=%2d  %15.12f\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        Mc_AN,
                                                        Gc_AN,
                                                        al,
                                                        p,
                                                        *(*(*CGlobals::CntCoes.offset(Mc_AN as isize)).offset(al as isize))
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
    'port_c_scope_11114: {
        wan = 0 as ::core::ffi::c_int;
        while wan < CGlobals::SpeciesNum {
            'port_c_scope_11118: {
                Gc_AN = 1 as ::core::ffi::c_int;
                po = 0 as ::core::ffi::c_int;
                loop {
                    'port_c_scope_11122: {
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        if wan == wanA {
                            'port_c_scope_11140: {
                                ID = *CGlobals::G2ID.offset(Gc_AN as isize);
                                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                'port_c_scope_11143: {
                                    al = 0 as ::core::ffi::c_int;
                                    while al < *CGlobals::Spe_Total_CNO.offset(wan as isize) {
                                        'port_c_scope_11151: {
                                            'port_c_scope_11152: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < *(*CGlobals::Spe_Specified_Num
                                                    .offset(wan as isize))
                                                .offset(al as isize)
                                                {
                                                    'port_c_scope_11156: {
                                                        if ID == myid {
                                                            tmp0 = *(*(*CGlobals::CntCoes
                                                                .offset(Mc_AN as isize))
                                                            .offset(al as isize))
                                                            .offset(p as isize);
                                                        }
                                                        MPI_Bcast(
                                                            &raw mut tmp0
                                                                as *mut ::core::ffi::c_void,
                                                            1 as ::core::ffi::c_int,
                                                            &raw mut CGlobals::ompi_mpi_double
                                                                as *mut ::core::ffi::c_void
                                                                as MPI_Datatype,
                                                            ID,
                                                            CGlobals::mpi_comm_level1,
                                                        );
                                                        *(*(*CGlobals::CntCoes_Species
                                                            .offset(wan as isize))
                                                        .offset(al as isize))
                                                        .offset(p as isize) = tmp0;
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        al += 1;
                                    }
                                }
                                po = 1 as ::core::ffi::c_int;
                            }
                        }
                        Gc_AN += 1;
                    }
                    if !(po == 0 as ::core::ffi::c_int && Gc_AN <= CGlobals::atomnum) {
                        break;
                    }
                }
            }
            wan += 1;
        }
    }
    'port_c_scope_10062: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_10845: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_10850: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_10940: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_10951: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_10987: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_10991: {
                                                al = 0 as ::core::ffi::c_int;
                                                while al
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_10995: {
                                                        size1 += *(*CGlobals::Spe_Specified_Num
                                                            .offset(wan as isize))
                                                        .offset(al as isize);
                                                    }
                                                    al += 1;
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
                            'port_c_scope_10941: {
                                *Snd_CntCoes_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_10889: {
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
                            'port_c_scope_10890: {
                                *Rcv_CntCoes_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_10851: {
                        *Snd_CntCoes_Size.offset(myid as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_CntCoes_Size.offset(myid as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10064: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_10379: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_10384: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                            'port_c_scope_10622: {
                                size1 = *Snd_CntCoes_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_10626: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize) {
                                        'port_c_scope_10659: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_10663: {
                                                al = 0 as ::core::ffi::c_int;
                                                while al
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_10667: {
                                                        'port_c_scope_10668: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al as isize)
                                                            {
                                                                'port_c_scope_10672: {
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        *(*(*CGlobals::CntCoes
                                                                            .offset(
                                                                                Mc_AN as isize,
                                                                            ))
                                                                        .offset(al as isize))
                                                                        .offset(p as isize);
                                                                    num += 1;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    al += 1;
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
                            'port_c_scope_10419: {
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
                                'port_c_scope_10425: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize) {
                                        'port_c_scope_10437: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            'port_c_scope_10441: {
                                                al = 0 as ::core::ffi::c_int;
                                                while al
                                                    < *CGlobals::Spe_Total_CNO.offset(wan as isize)
                                                {
                                                    'port_c_scope_10445: {
                                                        'port_c_scope_10446: {
                                                            p = 0 as ::core::ffi::c_int;
                                                            while p
                                                                < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(wan as isize))
                                                                .offset(al as isize)
                                                            {
                                                                'port_c_scope_10450: {
                                                                    *(*(*CGlobals::CntCoes
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(al as isize))
                                                                    .offset(p as isize) =
                                                                        *tmp_array2
                                                                            .offset(num as isize);
                                                                    num += 1;
                                                                }
                                                                p += 1;
                                                            }
                                                        }
                                                    }
                                                    al += 1;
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
                            'port_c_scope_10389: {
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
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10066: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10343: {
                free(*tmp_index.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_index as *mut ::core::ffi::c_void);
    'port_c_scope_10068: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10276: {
                'port_c_scope_10277: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_10292: {
                            free(*(*tmp_index1.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*tmp_index1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_index1 as *mut ::core::ffi::c_void);
    'port_c_scope_10070: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10208: {
                'port_c_scope_10209: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_10224: {
                            free(*(*tmp_index2.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*tmp_index2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_index2 as *mut ::core::ffi::c_void);
    free(Tmp_CntCoes as *mut ::core::ffi::c_void);
    'port_c_scope_10073: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_10164: {
                free(*Check_ko.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Check_ko as *mut ::core::ffi::c_void);
    free(Weight_ko as *mut ::core::ffi::c_void);
    free(Snd_CntCoes_Size as *mut ::core::ffi::c_void);
    free(Rcv_CntCoes_Size as *mut ::core::ffi::c_void);
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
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
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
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
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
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
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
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
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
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
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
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
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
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
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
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
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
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
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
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
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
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
