// Original source: source/Divide_Conquer.c.
// /**********************************************************************
//   Divide_Conquer.c:
//
//      Divide_Conquer.c is a subroutine to perform a divide and conquer
//      method for eigenvalue problem
//
//   Log of Divide_Conquer.c:
//
//      10/Dec/2003  Released by T.Ozaki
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
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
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
    fn EigenBand_lapack(
        A: *mut *mut dcomplex,
        W: *mut ::core::ffi::c_double,
        N0: ::core::ffi::c_int,
        MaxN: ::core::ffi::c_int,
        ev_flag: ::core::ffi::c_int,
    );
    #[link_name = "port_PrintMemory"]
    fn PrintMemory(
        name: *mut ::core::ffi::c_char,
        size0: ::core::ffi::c_long,
        mode: *mut ::core::ffi::c_char,
    );
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn omp_get_num_threads() -> ::core::ffi::c_int;
    fn omp_get_thread_num() -> ::core::ffi::c_int;
    fn omp_get_num_procs() -> ::core::ffi::c_int;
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
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
pub const MPI_SUM: MPI_Op = (&raw mut CGlobals::ompi_mpi_op_sum).cast();
#[no_mangle]
pub unsafe extern "C" fn Divide_Conquer(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut time0: ::core::ffi::c_double = 0.;
    if (CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int)
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10357: {
            time0 = DC_Col(mode, SCF_iter, Hks, OLP0, CDM, EDM, Eele0, Eele1);
        }
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10360: {
            time0 = DC_NonCol(mode, SCF_iter, Hks, ImNL, OLP0, CDM, EDM, Eele0, Eele1);
        }
    }
    return time0;
}
unsafe extern "C" fn DC_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut P_min: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 30.0f64;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut S_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut H_DC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EVal: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut PDOS_DC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut time4: ::core::ffi::c_double = 0.;
    let mut time5: ::core::ffi::c_double = 0.;
    let mut time6: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut sum4: ::core::ffi::c_double = 0.;
    let mut i1s: ::core::ffi::c_int = 0;
    let mut j1s: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_31188: {
            time1 = 0.0f64;
            time2 = 0.0f64;
            time3 = 0.0f64;
            time4 = 0.0f64;
            time5 = 0.0f64;
            time6 = 0.0f64;
        }
    }

    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_22384: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_30917: {
                let fresh10 = &raw mut *EVal.offset(spin as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_30919: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_30923: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_30951: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    *CGlobals::SNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    n2 = 1 as ::core::ffi::c_int;
                                    *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_30952: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    Anum = 1 as ::core::ffi::c_int;
                                    'port_c_scope_30955: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i
                                            <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_30982: {
                                                Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(i as isize);
                                                wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                                Anum +=
                                                    *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    NUM = Anum - 1 as ::core::ffi::c_int;
                                    *Msize.offset(Mc_AN as isize) = NUM;
                                    n2 = NUM + 3 as ::core::ffi::c_int;
                                }
                            }
                            m_size += n2;
                            let fresh11 =
                                &raw mut *(*EVal.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: EVal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_30856: {
            'port_c_scope_30857: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_30861: {
                        printf(
                            b"<DC> myid=%i Mc_AN=%2d Gc_AN=%2d Msize=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    Residues = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_22389: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_30526: {
                let fresh12 = &raw mut *Residues.offset(spin as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_30528: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_30532: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_30742: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                    n2 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_30743: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    n2 = *Msize.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                                }
                            }
                            let fresh13 =
                                &raw mut *(*Residues.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_30535: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_30539: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_30663: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_30664: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        let fresh14 = &raw mut *(*(*Residues
                                            .offset(spin as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh14 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(tno1 as size_t),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_30542: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_30557: {
                                                    let fresh15 = &raw mut *(*(*(*Residues
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh15 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(tno2 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_30559: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_30563: {
                                                                let fresh16 =
                                                                    &raw mut *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                *fresh16 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(n2 as size_t),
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
                                        m_size += tno1 * tno2 * n2;
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: Residues\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_22393: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_30401: {
                let fresh17 = &raw mut *PDOS_DC.offset(spin as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_30403: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_30407: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                n2 = 1 as ::core::ffi::c_int;
                            } else {
                                n2 = *Msize.offset(Mc_AN as isize) + 2 as ::core::ffi::c_int;
                            }
                            m_size += n2;
                            let fresh18 =
                                &raw mut *(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    'port_c_scope_22395: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_30030: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_30035: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_30140: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_30151: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_30187: {
                                            'port_c_scope_30188: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_30192: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_30197: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_30201: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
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
                                    MPI_INT,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_30141: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_30082: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_30083: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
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
                    'port_c_scope_30036: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_22397: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_29425: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_29430: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_29732: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_29736: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_29767: {
                                            'port_c_scope_29768: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_29772: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_29777: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_29781: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_29785: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_29789: {
                                                                                'port_c_scope_29790: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_29794: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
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
                                    MPI_DOUBLE,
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
                            'port_c_scope_29467: {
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
                                    MPI_DOUBLE,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_29472: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_29483: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_29485: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_29489: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_29494: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_29498: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_29502: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_29506: {
                                                                                'port_c_scope_29507: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_29511: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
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
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_29435: {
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
    if SCF_iter <= 2 as ::core::ffi::c_int {
        'port_c_scope_28470: {
            'port_c_scope_28471: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_29063: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_29068: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29173: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_29184: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_29220: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_29225: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_29229: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_29233: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_29237: {
                                                                            'port_c_scope_29238: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_29242: {
                                                                                        size1 += 1;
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
                                        *Snd_S_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_29174: {
                                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_29115: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_S_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_29116: {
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
                            'port_c_scope_29069: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_28473: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_28477: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_28482: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_28779: {
                                        size1 = *Snd_S_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_28783: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_28815: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_28820: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_28824: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_28828: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_28832: {
                                                                            'port_c_scope_28833: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_28837: {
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
                                            MPI_DOUBLE,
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
                                    'port_c_scope_28523: {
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
                                            MPI_DOUBLE,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_28529: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_28541: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_28546: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_28550: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_28554: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_28558: {
                                                                            'port_c_scope_28559: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_28563: {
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
                                    'port_c_scope_28487: {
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
    My_TZ = 0.0f64;
    'port_c_scope_22400: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_28427: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ = My_TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    {
        // Original shared locals written by C636: same-name raw views of their storage.
        let Etime_atom = &raw mut Etime_atom;
        let time1 = &raw mut time1;
        let time2 = &raw mut time2;
        let time3 = &raw mut time3;
        crate::port_openmp::parallel(&|| {
            // Original C636 private bindings; the join precedes the original continuation.
            let mut OMPID: ::core::ffi::c_int = 0;
            let mut Nthrds: ::core::ffi::c_int = 0;
            let mut Nprocs: ::core::ffi::c_int = 0;
            let mut Mc_AN: ::core::ffi::c_int = 0;
            let mut Stime_atom: ::core::ffi::c_double = 0.;
            let mut Gc_AN: ::core::ffi::c_int = 0;
            let mut wan: ::core::ffi::c_int = 0;
            let mut Anum: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
            let mut Gi: ::core::ffi::c_int = 0;
            let mut wanA: ::core::ffi::c_int = 0;
            let mut NUM: ::core::ffi::c_int = 0;
            let mut NUM1: ::core::ffi::c_int = 0;
            let mut n2: ::core::ffi::c_int = 0;
            let mut spin: ::core::ffi::c_int = 0;
            let mut S_DC: *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
            let mut H_DC: *mut *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
            let mut ko: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut M1: *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<::core::ffi::c_double>();
            let mut C: *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
            let mut ig: ::core::ffi::c_int = 0;
            let mut ian: ::core::ffi::c_int = 0;
            let mut ih: ::core::ffi::c_int = 0;
            let mut kl: ::core::ffi::c_int = 0;
            let mut jg: ::core::ffi::c_int = 0;
            let mut jan: ::core::ffi::c_int = 0;
            let mut Bnum: ::core::ffi::c_int = 0;
            let mut m: ::core::ffi::c_int = 0;
            let mut n: ::core::ffi::c_int = 0;
            let mut stime: ::core::ffi::c_double = 0.;
            let mut P_min: ::core::ffi::c_int = 0;
            let mut l: ::core::ffi::c_int = 0;
            let mut i1: ::core::ffi::c_int = 0;
            let mut j1: ::core::ffi::c_int = 0;
            let mut etime: ::core::ffi::c_double = 0.;
            let mut tmp1: ::core::ffi::c_double = 0.;
            let mut tmp2: ::core::ffi::c_double = 0.;
            let mut sum1: ::core::ffi::c_double = 0.;
            let mut sum2: ::core::ffi::c_double = 0.;
            let mut sum3: ::core::ffi::c_double = 0.;
            let mut sum4: ::core::ffi::c_double = 0.;
            let mut j1s: ::core::ffi::c_int = 0;
            let mut sum: ::core::ffi::c_double = 0.;
            let mut tno1: ::core::ffi::c_int = 0;
            let mut h_AN: ::core::ffi::c_int = 0;
            let mut Gh_AN: ::core::ffi::c_int = 0;
            let mut wanB: ::core::ffi::c_int = 0;
            let mut tno2: ::core::ffi::c_int = 0;
            'port_c_scope_22403: {
                OMPID = omp_get_thread_num();
                Nthrds = omp_get_num_threads();
                Nprocs = omp_get_num_procs();
                MP = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_25472: {
                    Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_25484: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            Anum = 1 as ::core::ffi::c_int;
                            'port_c_scope_25489: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_28263: {
                                        *MP.offset(i as isize) = Anum;
                                        Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(i as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                        Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    }
                                    i += 1;
                                }
                            }
                            NUM = Anum - 1 as ::core::ffi::c_int;
                            n2 = NUM + 3 as ::core::ffi::c_int;
                            S_DC = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_25493: {
                                i = 0 as ::core::ffi::c_int;
                                while i < n2 {
                                    'port_c_scope_28212: {
                                        let fresh19 = &raw mut *S_DC.offset(i as isize);
                                        *fresh19 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(n2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                            H_DC = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_25495: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_28137: {
                                        let fresh20 = &raw mut *H_DC.offset(spin as isize);
                                        *fresh20 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(n2 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_28139: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < n2 {
                                                'port_c_scope_28143: {
                                                    let fresh21 = &raw mut *(*H_DC
                                                        .offset(spin as isize))
                                                    .offset(i as isize);
                                                    *fresh21 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(n2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                            ko = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            M1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            C = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_25499: {
                                i = 0 as ::core::ffi::c_int;
                                while i < n2 {
                                    'port_c_scope_28076: {
                                        let fresh22 = &raw mut *C.offset(i as isize);
                                        *fresh22 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(n2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_25500: {
                                i = 0 as ::core::ffi::c_int;
                                while i
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_27655: {
                                        ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(i as isize);
                                        ian =
                                            *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(ig as isize)
                                                    as isize);
                                        Anum = *MP.offset(i as isize);
                                        ih = *CGlobals::S_G2M.offset(ig as isize);
                                        'port_c_scope_27660: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j
                                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                                            {
                                                'port_c_scope_27664: {
                                                    kl = *(*(*CGlobals::RMI1
                                                        .offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                    jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                        .offset(j as isize);
                                                    jan = *CGlobals::Spe_Total_CNO.offset(
                                                        *CGlobals::WhatSpecies.offset(jg as isize)
                                                            as isize,
                                                    );
                                                    Bnum = *MP.offset(j as isize);
                                                    if 0 as ::core::ffi::c_int <= kl {
                                                        'port_c_scope_27671: {
                                                            if SCF_iter <= 2 as ::core::ffi::c_int {
                                                                'port_c_scope_27875: {
                                                                    'port_c_scope_27876: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < ian {
                                                                            'port_c_scope_27880: {
                                                                                'port_c_scope_27881: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n < jan {
                                                                                        'port_c_scope_27885: {
                                                                                            *(*S_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize) = *(*(*(*OLP0
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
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
                                                            'port_c_scope_27790: {
                                                                spin = 0 as ::core::ffi::c_int;
                                                                while spin <= CGlobals::SpinP_switch
                                                                {
                                                                    'port_c_scope_27794: {
                                                                        'port_c_scope_27795: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_27799: {
                                                                                    'port_c_scope_27800: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_27804: {
                                                                                                *(*(*H_DC.offset(spin as isize))
                                                                                            .offset((Anum + m) as isize))
                                                                                            .offset((Bnum + n) as isize) = *(*(*(*(*Hks
                                                                                            .offset(spin as isize))
                                                                                            .offset(ih as isize))
                                                                                            .offset(kl as isize))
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
                                                        'port_c_scope_27672: {
                                                            if SCF_iter <= 2 as ::core::ffi::c_int {
                                                                'port_c_scope_27741: {
                                                                    'port_c_scope_27742: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < ian {
                                                                            'port_c_scope_27746: {
                                                                                'port_c_scope_27747: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n < jan {
                                                                                        'port_c_scope_27751: {
                                                                                            *(*S_DC.offset((Anum + m) as isize))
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
                                                            'port_c_scope_27674: {
                                                                spin = 0 as ::core::ffi::c_int;
                                                                while spin <= CGlobals::SpinP_switch
                                                                {
                                                                    'port_c_scope_27678: {
                                                                        'port_c_scope_27679: {
                                                                            m = 0 as ::core::ffi::c_int;
                                                                            while m < ian {
                                                                                'port_c_scope_27683: {
                                                                                    'port_c_scope_27684: {
                                                                                        n = 0 as ::core::ffi::c_int;
                                                                                        while n
                                                                                            < jan
                                                                                        {
                                                                                            'port_c_scope_27688: {
                                                                                                *(*(*H_DC.offset(spin as isize))
                                                                                            .offset((Anum + m) as isize))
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
                                    i += 1;
                                }
                            }
                            if SCF_iter <= 2 as ::core::ffi::c_int {
                                'port_c_scope_27340: {
                                    if measure_time != 0 as ::core::ffi::c_int {
                                        dtime(&raw mut stime);
                                    }

                                    Eigen_lapack(S_DC, ko, NUM, NUM);
                                    P_min = 1 as ::core::ffi::c_int;
                                    'port_c_scope_27412: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= NUM {
                                            'port_c_scope_27579: {
                                                if *ko.offset(l as isize) < OLP_eigen_cut {
                                                    'port_c_scope_27582: {
                                                        P_min = l + 1 as ::core::ffi::c_int;
                                                        if 3 as ::core::ffi::c_int
                                                            <= CGlobals::level_stdout
                                                        {
                                                            'port_c_scope_27586: {
                                                                printf(
                                                            b"<DC>  Negative EV of OLP %2d %15.12f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            l,
                                                            *ko.offset(l as isize),
                                                        );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            l += 1;
                                        }
                                    }
                                    *(*(*CGlobals::S12.offset(Mc_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                        P_min as ::core::ffi::c_double;
                                    'port_c_scope_27414: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l < P_min {
                                            *M1.offset(l as isize) = 0.0f64;
                                            l += 1;
                                        }
                                    }
                                    'port_c_scope_27415: {
                                        l = P_min;
                                        while l <= NUM {
                                            *M1.offset(l as isize) =
                                                1.0f64 / sqrt(*ko.offset(l as isize));
                                            l += 1;
                                        }
                                    }
                                    'port_c_scope_27416: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= NUM {
                                            'port_c_scope_27437: {
                                                'port_c_scope_27438: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= NUM {
                                                        'port_c_scope_27442: {
                                                            *(*S_DC.offset(i1 as isize))
                                                                .offset(j1 as isize) = *(*S_DC
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize)
                                                                * *M1.offset(j1 as isize);
                                                            *(*(*CGlobals::S12
                                                                .offset(Mc_AN as isize))
                                                            .offset(i1 as isize))
                                                            .offset(j1 as isize) = *(*S_DC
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
                                    if measure_time != 0 as ::core::ffi::c_int {
                                        'port_c_scope_27419: {
                                            dtime(&raw mut etime);
                                            (*time1) += etime - stime;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_27341: {
                                    P_min = *(*(*CGlobals::S12.offset(Mc_AN as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as ::core::ffi::c_int;
                                    'port_c_scope_27343: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= NUM {
                                            'port_c_scope_27347: {
                                                'port_c_scope_27348: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= NUM {
                                                        'port_c_scope_27352: {
                                                            *(*S_DC.offset(i1 as isize))
                                                                .offset(j1 as isize) =
                                                                *(*(*CGlobals::S12
                                                                    .offset(Mc_AN as isize))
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
                                }
                            }
                            'port_c_scope_25502: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_25665: {
                                        if measure_time != 0 as ::core::ffi::c_int {
                                            dtime(&raw mut stime);
                                        }

                                        'port_c_scope_25667: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= NUM {
                                                'port_c_scope_27247: {
                                                    'port_c_scope_27248: {
                                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                                        while j1 <= NUM {
                                                            'port_c_scope_27252: {
                                                                tmp1 = *(*S_DC.offset(i1 as isize))
                                                                    .offset(j1 as isize);
                                                                tmp2 = *(*S_DC.offset(j1 as isize))
                                                                    .offset(i1 as isize);
                                                                *(*S_DC.offset(i1 as isize))
                                                                    .offset(j1 as isize) = tmp2;
                                                                *(*S_DC.offset(j1 as isize))
                                                                    .offset(i1 as isize) = tmp1;
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        'port_c_scope_25668: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM - 3 as ::core::ffi::c_int {
                                                'port_c_scope_27011: {
                                                    'port_c_scope_27012: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_27016: {
                                                                sum1 = 0.0f64;
                                                                sum2 = 0.0f64;
                                                                sum3 = 0.0f64;
                                                                sum4 = 0.0f64;
                                                                'port_c_scope_27021: {
                                                                    l = 1 as ::core::ffi::c_int;
                                                                    while l <= NUM {
                                                                        'port_c_scope_27083: {
                                                                            sum1 += *(*(*H_DC
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                                * *(*S_DC.offset(
                                                                                    j1 as isize,
                                                                                ))
                                                                                .offset(l as isize);
                                                                            sum2
                                                                        += *(*(*H_DC.offset(spin as isize)).offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                            * *(*S_DC.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum3
                                                                        += *(*(*H_DC.offset(spin as isize)).offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                            * *(*S_DC.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum4
                                                                        += *(*(*H_DC.offset(spin as isize)).offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                            * *(*S_DC.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*C.offset(j1 as isize))
                                                                    .offset(i1 as isize) = sum1;
                                                                *(*C.offset(
                                                                    (j1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize) = sum2;
                                                                *(*C.offset(
                                                                    (j1 + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize) = sum3;
                                                                *(*C.offset(
                                                                    (j1 + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize) = sum4;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 = j1 + 4 as ::core::ffi::c_int;
                                            }
                                        }
                                        j1s = NUM - NUM % 4 as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int;
                                        'port_c_scope_25670: {
                                            j1 = j1s;
                                            while j1 <= NUM {
                                                'port_c_scope_26916: {
                                                    'port_c_scope_26917: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_26921: {
                                                                sum = 0.0f64;
                                                                'port_c_scope_26923: {
                                                                    l = 1 as ::core::ffi::c_int;
                                                                    while l <= NUM {
                                                                        'port_c_scope_26940: {
                                                                            sum += *(*(*H_DC
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(i1 as isize))
                                                                            .offset(l as isize)
                                                                                * *(*S_DC.offset(
                                                                                    j1 as isize,
                                                                                ))
                                                                                .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*C.offset(j1 as isize))
                                                                    .offset(i1 as isize) = sum;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        'port_c_scope_25671: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM - 3 as ::core::ffi::c_int {
                                                'port_c_scope_26680: {
                                                    'port_c_scope_26681: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_26685: {
                                                                sum1 = 0.0f64;
                                                                sum2 = 0.0f64;
                                                                sum3 = 0.0f64;
                                                                sum4 = 0.0f64;
                                                                'port_c_scope_26690: {
                                                                    l = 1 as ::core::ffi::c_int;
                                                                    while l <= NUM {
                                                                        'port_c_scope_26768: {
                                                                            sum1 += *(*S_DC
                                                                                .offset(
                                                                                    i1 as isize,
                                                                                ))
                                                                            .offset(l as isize)
                                                                                * *(*C.offset(
                                                                                    j1 as isize,
                                                                                ))
                                                                                .offset(l as isize);
                                                                            sum2
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*C.offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum3
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*C.offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum4
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*C.offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(j1 as isize))
                                                                .offset(i1 as isize) = sum1;
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(
                                                                        (j1 + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                .offset(i1 as isize) = sum2;
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(
                                                                        (j1 + 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                .offset(i1 as isize) = sum3;
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(
                                                                        (j1 + 3
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                .offset(i1 as isize) = sum4;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 = j1 + 4 as ::core::ffi::c_int;
                                            }
                                        }
                                        j1s = NUM - NUM % 4 as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int;
                                        'port_c_scope_25673: {
                                            j1 = j1s;
                                            while j1 <= NUM {
                                                'port_c_scope_26585: {
                                                    'port_c_scope_26586: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_26590: {
                                                                sum1 = 0.0f64;
                                                                'port_c_scope_26592: {
                                                                    l = 1 as ::core::ffi::c_int;
                                                                    while l <= NUM {
                                                                        'port_c_scope_26613: {
                                                                            sum1 += *(*S_DC
                                                                                .offset(
                                                                                    i1 as isize,
                                                                                ))
                                                                            .offset(l as isize)
                                                                                * *(*C.offset(
                                                                                    j1 as isize,
                                                                                ))
                                                                                .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(j1 as isize))
                                                                .offset(i1 as isize) = sum1;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        'port_c_scope_25674: {
                                            i1 = P_min;
                                            while i1 <= NUM {
                                                'port_c_scope_26521: {
                                                    'port_c_scope_26522: {
                                                        j1 = P_min;
                                                        while j1 <= NUM {
                                                            'port_c_scope_26526: {
                                                                *(*C.offset(
                                                                    (j1 - (P_min
                                                                        - 1 as ::core::ffi::c_int))
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (i1 - (P_min
                                                                        - 1 as ::core::ffi::c_int))
                                                                        as isize,
                                                                ) = *(*(*H_DC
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
                                        NUM1 = NUM - (P_min - 1 as ::core::ffi::c_int);
                                        Eigen_lapack(C, ko, NUM1, NUM1);
                                        'port_c_scope_25677: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= NUM {
                                                'port_c_scope_26450: {
                                                    'port_c_scope_26451: {
                                                        j1 = 1 as ::core::ffi::c_int;
                                                        while j1 <= NUM1 {
                                                            'port_c_scope_26455: {
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(j1 as isize))
                                                                .offset(i1 as isize) = *(*C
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
                                        'port_c_scope_25678: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= NUM {
                                                'port_c_scope_26369: {
                                                    'port_c_scope_26370: {
                                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                                        while j1 <= NUM {
                                                            'port_c_scope_26374: {
                                                                tmp1 = *(*S_DC.offset(i1 as isize))
                                                                    .offset(j1 as isize);
                                                                tmp2 = *(*S_DC.offset(j1 as isize))
                                                                    .offset(i1 as isize);
                                                                *(*S_DC.offset(i1 as isize))
                                                                    .offset(j1 as isize) = tmp2;
                                                                *(*S_DC.offset(j1 as isize))
                                                                    .offset(i1 as isize) = tmp1;
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        'port_c_scope_25679: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM1 {
                                                'port_c_scope_26308: {
                                                    'port_c_scope_26309: {
                                                        l = NUM;
                                                        while P_min <= l {
                                                            'port_c_scope_26313: {
                                                                *(*(*H_DC.offset(spin as isize))
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize) = *(*(*H_DC
                                                                    .offset(spin as isize))
                                                                .offset(j1 as isize))
                                                                .offset(
                                                                    (l - (P_min
                                                                        - 1 as ::core::ffi::c_int))
                                                                        as isize,
                                                                );
                                                            }
                                                            l -= 1;
                                                        }
                                                    }
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        'port_c_scope_25680: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= NUM - 3 as ::core::ffi::c_int {
                                                'port_c_scope_26067: {
                                                    'port_c_scope_26068: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_26072: {
                                                                sum1 = 0.0f64;
                                                                sum2 = 0.0f64;
                                                                sum3 = 0.0f64;
                                                                sum4 = 0.0f64;
                                                                'port_c_scope_26077: {
                                                                    l = P_min;
                                                                    while l <= NUM {
                                                                        'port_c_scope_26143: {
                                                                            sum1 += *(*S_DC
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize)
                                                                        * *(*(*H_DC.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize);
                                                                            sum2
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*(*H_DC.offset(spin as isize))
                                                                                .offset((j1 + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum3
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*(*H_DC.offset(spin as isize))
                                                                                .offset((j1 + 2 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                            sum4
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * *(*(*H_DC.offset(spin as isize))
                                                                                .offset((j1 + 3 as ::core::ffi::c_int) as isize))
                                                                                .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*C.offset(i1 as isize))
                                                                    .offset(j1 as isize) = sum1;
                                                                *(*C.offset(i1 as isize)).offset(
                                                                    (j1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = sum2;
                                                                *(*C.offset(i1 as isize)).offset(
                                                                    (j1 + 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = sum3;
                                                                *(*C.offset(i1 as isize)).offset(
                                                                    (j1 + 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ) = sum4;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 = j1 + 4 as ::core::ffi::c_int;
                                            }
                                        }
                                        j1s = NUM - NUM % 4 as ::core::ffi::c_int
                                            + 1 as ::core::ffi::c_int;
                                        'port_c_scope_25682: {
                                            j1 = j1s;
                                            while j1 <= NUM {
                                                'port_c_scope_25967: {
                                                    'port_c_scope_25968: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1 <= NUM {
                                                            'port_c_scope_25972: {
                                                                sum = 0.0f64;
                                                                'port_c_scope_25974: {
                                                                    l = P_min;
                                                                    while l <= NUM {
                                                                        'port_c_scope_25993: {
                                                                            sum += *(*S_DC
                                                                        .offset(i1 as isize))
                                                                    .offset(l as isize)
                                                                        * *(*(*H_DC.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize);
                                                                        }
                                                                        l += 1;
                                                                    }
                                                                }
                                                                *(*C.offset(i1 as isize))
                                                                    .offset(j1 as isize) = sum;
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 += 1;
                                            }
                                        }
                                        if measure_time != 0 as ::core::ffi::c_int {
                                            'port_c_scope_25949: {
                                                dtime(&raw mut etime);
                                                (*time2) += etime - stime;
                                            }
                                        }
                                        if measure_time != 0 as ::core::ffi::c_int {
                                            dtime(&raw mut stime);
                                        }

                                        'port_c_scope_25685: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= NUM {
                                                'port_c_scope_25913: {
                                                    *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(
                                                        (i1 - 1 as ::core::ffi::c_int) as isize,
                                                    ) = 1000.0f64;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        'port_c_scope_25686: {
                                            i1 = 1 as ::core::ffi::c_int;
                                            while i1 <= NUM1 {
                                                'port_c_scope_25878: {
                                                    *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(
                                                        (i1 - 1 as ::core::ffi::c_int) as isize,
                                                    ) = *ko.offset(i1 as isize);
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        'port_c_scope_25689: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_25710: {
                                                    'port_c_scope_25711: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_25715: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize);
                                                                Bnum = *MP.offset(h_AN as isize);
                                                                'port_c_scope_25720: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        'port_c_scope_25724: {
                                                                            'port_c_scope_25725: {
                                                                                i1 =
                                                                            1 as ::core::ffi::c_int;
                                                                                while i1 <= NUM1 {
                                                                                    'port_c_scope_25729: {
                                                                                        *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset((i1 - 1 as ::core::ffi::c_int) as isize) = *(*C
                                                                                    .offset((1 as ::core::ffi::c_int + i) as isize))
                                                                                    .offset(i1 as isize)
                                                                                    * *(*C.offset((Bnum + j) as isize)).offset(i1 as isize);
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        if measure_time != 0 as ::core::ffi::c_int {
                                            'port_c_scope_25692: {
                                                dtime(&raw mut etime);
                                                (*time3) += etime - stime;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                            'port_c_scope_25503: {
                                i = 0 as ::core::ffi::c_int;
                                while i < n2 {
                                    'port_c_scope_25642: {
                                        free(*S_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(S_DC as *mut ::core::ffi::c_void);
                            'port_c_scope_25505: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= CGlobals::SpinP_switch {
                                    'port_c_scope_25584: {
                                        'port_c_scope_25585: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < n2 {
                                                'port_c_scope_25600: {
                                                    free(
                                                        *(*H_DC.offset(spin as isize))
                                                            .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *H_DC.offset(spin as isize) as *mut ::core::ffi::c_void
                                        );
                                    }
                                    spin += 1;
                                }
                            }
                            free(H_DC as *mut ::core::ffi::c_void);
                            free(ko as *mut ::core::ffi::c_void);
                            free(M1 as *mut ::core::ffi::c_void);
                            'port_c_scope_25509: {
                                i = 0 as ::core::ffi::c_int;
                                while i < n2 {
                                    'port_c_scope_25539: {
                                        free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(C as *mut ::core::ffi::c_void);
                            // Original C1063-C1064 race on shared Etime_atom: only these original statements are serialized.
                            crate::port_openmp::port_critical(|| {
                                dtime(&raw mut *Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    (*Etime_atom) - Stime_atom;
                            });
                        }
                        Mc_AN += Nthrds;
                    }
                }
                free(MP as *mut ::core::ffi::c_void);
            }
        });
    }
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_22905: {
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }

            crate::port_openmp::parallel(&|| {
                // Original C1082 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut spin: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tno1: ::core::ffi::c_int = 0;
                let mut i1: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tno2: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut tmp1: ::core::ffi::c_double = 0.;
                'port_c_scope_23651: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_25166: {
                        Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_25170: {
                                'port_c_scope_25171: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_25175: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            'port_c_scope_25180: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 < *Msize.offset(Mc_AN as isize) {
                                                    'port_c_scope_25358: {
                                                        *(*(*PDOS_DC.offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(i1 as isize) = 0.0f64;
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                            'port_c_scope_25181: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_25203: {
                                                        'port_c_scope_25204: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_25208: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    wanB = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(wanB as isize);
                                                                    'port_c_scope_25212: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_25216: {
                                                                                tmp1 = *(*(*(*OLP0.offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                                'port_c_scope_25218: {
                                                                                    i1 = 0 as ::core::ffi::c_int;
                                                                                    while i1 < *Msize
                                                                                    .offset(
                                                                                    Mc_AN as isize,
                                                                                ) {
                                                                                    'port_c_scope_25222: {
                                                                                        *(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                            .offset(i1 as isize)
                                                                                            += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(i1 as isize) * tmp1;
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                                }
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            dtime(&raw mut Etime_atom);
                                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                Etime_atom - Stime_atom;
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            Mc_AN += Nthrds;
                        }
                    }
                }
            });
            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_25148: {
                    dtime(&raw mut etime);
                    time4 += etime - stime;
                }
            }
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }

            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 30.0f64;
            ChemP_MIN = -30.0f64;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                spin_degeneracy = 2.0f64;
            } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                spin_degeneracy = 1.0f64;
            }
            loop {
                'port_c_scope_24818: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    My_Num_State = 0.0f64;
                    'port_c_scope_24832: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= CGlobals::SpinP_switch {
                            'port_c_scope_24940: {
                                'port_c_scope_24941: {
                                    Mc_AN = 1 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_24945: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            'port_c_scope_24948: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *Msize.offset(Mc_AN as isize) {
                                                    'port_c_scope_24970: {
                                                        x = (*(*(*EVal.offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(i as isize)
                                                            - CGlobals::ChemP)
                                                            * CGlobals::Beta;
                                                        if x <= -max_x {
                                                            x = -max_x;
                                                        }
                                                        if max_x <= x {
                                                            x = max_x;
                                                        }
                                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                        My_Num_State += spin_degeneracy
                                                            * FermiF
                                                            * *(*(*PDOS_DC.offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                            .offset(i as isize);
                                                    }
                                                    i += 1;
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
                            spin += 1;
                        }
                    }
                    MPI_Barrier(CGlobals::mpi_comm_level1);
                    MPI_Allreduce(
                        &raw mut My_Num_State as *const ::core::ffi::c_void,
                        &raw mut Num_State as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_DOUBLE,
                        MPI_SUM,
                        CGlobals::mpi_comm_level1,
                    );
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-11f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    if myid == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_24843: {
                            printf(
                                b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                                TZ,
                                Num_State,
                            );
                        }
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_23662: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_24634: {
                        'port_c_scope_24635: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_24639: {
                                    dtime(&raw mut Stime_atom);
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    'port_c_scope_24642: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *Msize.offset(Mc_AN as isize) {
                                            'port_c_scope_24664: {
                                                x = (*(*(*EVal.offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                .offset(i as isize)
                                                    - CGlobals::ChemP)
                                                    * CGlobals::Beta;
                                                if x <= -max_x {
                                                    x = -max_x;
                                                }
                                                if max_x <= x {
                                                    x = max_x;
                                                }
                                                FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                My_Eele0[spin as usize] += FermiF
                                                    * *(*(*EVal.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                    * *(*(*PDOS_DC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(i as isize);
                                            }
                                            i += 1;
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
                    spin += 1;
                }
            }
            'port_c_scope_23663: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_24580: {
                        MPI_Barrier(CGlobals::mpi_comm_level1);
                        MPI_Allreduce(
                            (&raw mut My_Eele0 as *mut ::core::ffi::c_double).offset(spin as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            Eele0.offset(spin as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            MPI_SUM,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                    spin += 1;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_24562: {
                    *Eele0.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele0.offset(0 as ::core::ffi::c_int as isize);
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_24546: {
                    dtime(&raw mut etime);
                    time5 += etime - stime;
                }
            }
            if measure_time != 0 as ::core::ffi::c_int {
                dtime(&raw mut stime);
            }
            'port_c_scope_23667: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_24367: {
                        'port_c_scope_24368: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_24372: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_24376: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_24380: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_24384: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_24388: {
                                                            'port_c_scope_24389: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_24393: {
                                                                        *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = 0.0f64;
                                                                        *(*(*(*(*EDM.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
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
                                            h_AN += 1;
                                        }
                                    }
                                }
                                Mc_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            crate::port_openmp::parallel(&|| {
                // Original C1260 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut spin: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tno1: ::core::ffi::c_int = 0;
                let mut i1: ::core::ffi::c_int = 0;
                let mut x: ::core::ffi::c_double = 0.;
                let mut FermiF: ::core::ffi::c_double = 0.;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tno2: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut tmp1: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                'port_c_scope_23668: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_24007: {
                        Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_24011: {
                                'port_c_scope_24012: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_24016: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                            'port_c_scope_24021: {
                                                i1 = 0 as ::core::ffi::c_int;
                                                while i1 < *Msize.offset(Mc_AN as isize) {
                                                    'port_c_scope_24045: {
                                                        x = (*(*(*EVal.offset(spin as isize))
                                                            .offset(Mc_AN as isize))
                                                        .offset(i1 as isize)
                                                            - CGlobals::ChemP)
                                                            * CGlobals::Beta;
                                                        if x <= -max_x {
                                                            x = -max_x;
                                                        }
                                                        if max_x <= x {
                                                            x = max_x;
                                                        }
                                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                        'port_c_scope_24050: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_24054: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    wanB = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(wanB as isize);
                                                                    'port_c_scope_24058: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_24062: {
                                                                                'port_c_scope_24063: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_24067: {
                                                                                            tmp1 = FermiF
                                                                                            * *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(i1 as isize);
                                                                                            *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize) += tmp1;
                                                                                            *(*(*(*(*EDM.offset(spin as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(h_AN as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize)
                                                                                            += tmp1
                                                                                                * *(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                                    .offset(i1 as isize);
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
                                                    i1 += 1;
                                                }
                                            }
                                            dtime(&raw mut Etime_atom);
                                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                Etime_atom - Stime_atom;
                                        }
                                        spin += 1;
                                    }
                                }
                            }
                            Mc_AN += Nthrds;
                        }
                    }
                }
            });
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele1[1 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_23671: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_23810: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_23814: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_23818: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(j as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    'port_c_scope_23822: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < tnoA {
                                            'port_c_scope_23826: {
                                                'port_c_scope_23827: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < tnoB {
                                                        'port_c_scope_23831: {
                                                            'port_c_scope_23832: {
                                                                spin = 0 as ::core::ffi::c_int;
                                                                while spin <= CGlobals::SpinP_switch
                                                                {
                                                                    'port_c_scope_23836: {
                                                                        My_Eele1[spin as usize]
                                                                            += *(*(*(*(*CDM.offset(spin as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(spin as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize);
                                                                    }
                                                                    spin += 1;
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
                                j += 1;
                            }
                        }
                    }
                    MA_AN += 1;
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            'port_c_scope_23673: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_23757: {
                        MPI_Allreduce(
                            (&raw mut My_Eele1 as *mut ::core::ffi::c_double).offset(spin as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            Eele1.offset(spin as isize) as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            MPI_SUM,
                            CGlobals::mpi_comm_level1,
                        );
                    }
                    spin += 1;
                }
            }
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_23739: {
                    *Eele1.offset(1 as ::core::ffi::c_int as isize) =
                        *Eele1.offset(0 as ::core::ffi::c_int as isize);
                }
            }
            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
                'port_c_scope_23696: {
                    printf(
                        b"Eele00=%15.12f Eele01=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                        *Eele0.offset(1 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele10=%15.12f Eele11=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                        *Eele1.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }

            if measure_time != 0 as ::core::ffi::c_int {
                'port_c_scope_23678: {
                    dtime(&raw mut etime);
                    time6 += etime - stime;
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_22908: {
            Save_DOS_Col(Residues, OLP0, EVal, Msize);
        }
    }

    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_22867: {
            printf(b"Divide_Conquer myid=%2d time1=%7.3f time2=%7.3f time3=%7.3f time4=%7.3f time5=%7.3f time6=%7.3f\n\0" as *const u8 as *const ::core::ffi::c_char, myid,time1,time2,time3,time4,time5,time6);
            fflush(CGlobals::stdout);
        }
    }
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
    free(Msize as *mut ::core::ffi::c_void);
    'port_c_scope_22411: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_22783: {
                'port_c_scope_22784: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_22799: {
                            free(*(*EVal.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*EVal.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    'port_c_scope_22413: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_22513: {
                'port_c_scope_22514: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_22529: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_22709: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_22710: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            'port_c_scope_22531: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_22550: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_22653: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_22654: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        'port_c_scope_22552: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_22576: {
                                                    'port_c_scope_22577: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_22605: {
                                                                free(
                                                                    *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*Residues.offset(spin as isize))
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
                                            *(*(*Residues.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Residues as *mut ::core::ffi::c_void);
    'port_c_scope_22415: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_22453: {
                'port_c_scope_22454: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_22470: {
                            free(*(*PDOS_DC.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*PDOS_DC.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    firsttime = 0 as ::core::ffi::c_int;
    return time0;
}
unsafe extern "C" fn DC_NonCol(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut NUM1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut P_min: ::core::ffi::c_int = 0;
    let mut m_size: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut loopN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut ompi: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut My_TZ: ::core::ffi::c_double = 0.;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut My_Num_State: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut sum_r: ::core::ffi::c_double = 0.;
    let mut sum_i: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut sum1_r: ::core::ffi::c_double = 0.;
    let mut sum1_i: ::core::ffi::c_double = 0.;
    let mut sum2_r: ::core::ffi::c_double = 0.;
    let mut sum2_i: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut My_Eele0: [::core::ffi::c_double; 2] = [0.; 2];
    let mut My_Eele1: [::core::ffi::c_double; 2] = [0.; 2];
    let mut max_x: ::core::ffi::c_double = 50.0f64;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut spin_degeneracy: ::core::ffi::c_double = 0.;
    let mut S_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut H_DC: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut EVal: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Residues: *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut dcomplex>();
    let mut PDOS_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Msize: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut omp_tmp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_iHNL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_iHNL_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut Nthrds0: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    dtime(&raw mut TStime);
    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_iHNL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_iHNL_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    m_size = 0 as ::core::ffi::c_int;
    Msize = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    EVal = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10443: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_22019: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_22043: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            1 as ::core::ffi::c_int;
                        *CGlobals::SNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        n2 = 1 as ::core::ffi::c_int;
                        *Msize.offset(Mc_AN as isize) = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_22044: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Anum = 1 as ::core::ffi::c_int;
                        'port_c_scope_22047: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_22076: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Anum = Anum + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        NUM = Anum - 1 as ::core::ffi::c_int;
                        *Msize.offset(Mc_AN as isize) = NUM;
                        n2 = 2 as ::core::ffi::c_int * NUM + 3 as ::core::ffi::c_int;
                    }
                }
                m_size += n2;
                let fresh0 = &raw mut *EVal.offset(Mc_AN as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Mc_AN += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: EVal\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_21958: {
            'port_c_scope_21959: {
                Mc_AN = 1 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_21963: {
                        printf(
                            b"<DC> myid=%i Mc_AN=%2d Gc_AN=%2d Msize=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            myid,
                            Mc_AN,
                            *CGlobals::M2G.offset(Mc_AN as isize),
                            *Msize.offset(Mc_AN as isize),
                        );
                    }
                    Mc_AN += 1;
                }
            }
        }
    }
    m_size = 0 as ::core::ffi::c_int;
    Residues = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut *mut dcomplex;
    'port_c_scope_10448: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 3 as ::core::ffi::c_int {
            'port_c_scope_21631: {
                let fresh1 = &raw mut *Residues.offset(spin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t)
                        .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut *mut dcomplex;
                'port_c_scope_21633: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_21637: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21847: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                    n2 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21848: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    n2 = 2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize)
                                        + 2 as ::core::ffi::c_int;
                                }
                            }
                            let fresh2 =
                                &raw mut *(*Residues.offset(spin as isize)).offset(Mc_AN as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut *mut *mut *mut dcomplex;
                            'port_c_scope_21640: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_21644: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_21768: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_21769: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        let fresh3 = &raw mut *(*(*Residues.offset(spin as isize))
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh3 = malloc(
                                            (::core::mem::size_of::<*mut *mut dcomplex>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut *mut *mut dcomplex;
                                        'port_c_scope_21647: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_21662: {
                                                    let fresh4 = &raw mut *(*(*(*Residues
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize);
                                                    *fresh4 = malloc(
                                                        (::core::mem::size_of::<*mut dcomplex>()
                                                            as size_t)
                                                            .wrapping_mul(tno2 as size_t),
                                                    )
                                                        as *mut *mut dcomplex;
                                                    'port_c_scope_21664: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_21668: {
                                                                let fresh5 =
                                                                    &raw mut *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                *fresh5 =
                                                                    malloc(
                                                                        (::core::mem::size_of::<
                                                                            dcomplex,
                                                                        >(
                                                                        )
                                                                            as size_t)
                                                                            .wrapping_mul(
                                                                                n2 as size_t,
                                                                            ),
                                                                    )
                                                                        as *mut dcomplex;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        m_size += tno1 * tno2 * n2;
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: Residues\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<dcomplex>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    m_size = 0 as ::core::ffi::c_int;
    PDOS_DC = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10452: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_21539: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    n2 = 1 as ::core::ffi::c_int;
                } else {
                    n2 = 2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize)
                        + 2 as ::core::ffi::c_int;
                }
                m_size += n2;
                let fresh6 = &raw mut *PDOS_DC.offset(Mc_AN as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Mc_AN += 1;
        }
    }
    if firsttime != 0 {
        PrintMemory(
            b"Divide_Conquer: PDOS_DC\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char,
            (::core::mem::size_of::<::core::ffi::c_double>() as usize).wrapping_mul(m_size as usize)
                as ::core::ffi::c_long,
            NULL.cast::<::core::ffi::c_char>(),
        );
    }
    {
        // Original shared locals written by C1645: same-name raw views of their storage.
        let Nthrds0 = &raw mut Nthrds0;
        crate::port_openmp::parallel(&|| {
            // Original C1645 private bindings; the join precedes the original continuation.

            'port_c_scope_10454: {
                // Original C1647-C1647 race on shared Nthrds0: only these original statements are serialized.
                crate::port_openmp::port_critical(|| {
                    (*Nthrds0) = omp_get_num_threads();
                });
            }
        });
    }
    omp_tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Nthrds0 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10456: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_21122: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_21127: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21232: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_21243: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_21279: {
                                            'port_c_scope_21280: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_21284: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_21289: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_21293: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_21297: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_21301: {
                                                                                'port_c_scope_21302: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_21306: {
                                                                                            size1 += 1;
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
                                *Snd_H_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_21233: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21174: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_21175: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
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
                    'port_c_scope_21128: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10458: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_20517: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_20522: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20824: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_20828: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_20859: {
                                            'port_c_scope_20860: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_20864: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_20869: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_20873: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_20877: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_20881: {
                                                                                'port_c_scope_20882: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_20886: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*Hks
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
                                    MPI_DOUBLE,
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
                            'port_c_scope_20559: {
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
                                    MPI_DOUBLE,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_20564: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_20575: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_20577: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_20581: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_20586: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_20590: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_20594: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_20598: {
                                                                                'port_c_scope_20599: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_20603: {
                                                                                            *(*(*(*(*Hks.offset(spin as isize)).offset(Mc_AN as isize))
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
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20527: {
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
    if CGlobals::SO_switch == 1 as ::core::ffi::c_int
        || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_19500: {
            'port_c_scope_19501: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_20119: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_20124: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_20229: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_20240: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_20276: {
                                                    'port_c_scope_20277: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_20281: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_20286: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_20290: {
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
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_20294: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_20298: {
                                                                                        'port_c_scope_20299: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_20303: {
                                                                                                    size1 += 1;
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
                                                so += 1;
                                            }
                                        }
                                        *Snd_iHNL_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_20230: {
                                        *Snd_iHNL_Size.offset(IDS as isize) =
                                            0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_20171: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_iHNL_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_20172: {
                                        *Rcv_iHNL_Size.offset(IDR as isize) =
                                            0 as ::core::ffi::c_int;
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
                            'port_c_scope_20125: {
                                *Snd_iHNL_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_iHNL_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_19503: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_19507: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_19512: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19818: {
                                        size1 = *Snd_iHNL_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_19822: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_19853: {
                                                    'port_c_scope_19854: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Snd_Num
                                                            .offset(IDS as isize)
                                                            + *CGlobals::S_Snd_Num
                                                                .offset(IDS as isize)
                                                        {
                                                            'port_c_scope_19858: {
                                                                Mc_AN = *(*CGlobals::Snd_MAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Gc_AN = *(*CGlobals::Snd_GAN
                                                                    .offset(IDS as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_19863: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_19867: {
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
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_19871: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_19875: {
                                                                                        'port_c_scope_19876: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_19880: {
                                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*ImNL
                                                                                                        .offset(so as isize))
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
                                                so += 1;
                                            }
                                        }
                                        MPI_Isend(
                                            tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_void,
                                            size1,
                                            MPI_DOUBLE,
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
                                    'port_c_scope_19549: {
                                        size2 = *Rcv_iHNL_Size.offset(IDR as isize);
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
                                            MPI_DOUBLE,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_19554: {
                                            so = 0 as ::core::ffi::c_int;
                                            while so
                                                < CGlobals::List_YOUSO
                                                    [5 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_19565: {
                                                    Mc_AN = *CGlobals::S_TopMAN
                                                        .offset(IDR as isize)
                                                        - 1 as ::core::ffi::c_int;
                                                    'port_c_scope_19567: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *CGlobals::F_Rcv_Num
                                                            .offset(IDR as isize)
                                                            + *CGlobals::S_Rcv_Num
                                                                .offset(IDR as isize)
                                                        {
                                                            'port_c_scope_19571: {
                                                                Mc_AN += 1;
                                                                Gc_AN = *(*CGlobals::Rcv_GAN
                                                                    .offset(IDR as isize))
                                                                .offset(n as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                'port_c_scope_19576: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_19580: {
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
                                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                            'port_c_scope_19584: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno1 {
                                                                                    'port_c_scope_19588: {
                                                                                        'port_c_scope_19589: {
                                                                                            j = 0 as ::core::ffi::c_int;
                                                                                            while j < tno2 {
                                                                                                'port_c_scope_19593: {
                                                                                                    *(*(*(*(*ImNL.offset(so as isize)).offset(Mc_AN as isize))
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
                                                so += 1;
                                            }
                                        }
                                        free(tmp_array2 as *mut ::core::ffi::c_void);
                                    }
                                }
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19517: {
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
    if SCF_iter <= 2 as ::core::ffi::c_int {
        'port_c_scope_18535: {
            'port_c_scope_18536: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_19139: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_19144: {
                                tag = 999 as ::core::ffi::c_int;
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19250: {
                                        size1 = 0 as ::core::ffi::c_int;
                                        'port_c_scope_19261: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_19297: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_19302: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_19306: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_19310: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_19314: {
                                                                            'port_c_scope_19315: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_19319: {
                                                                                        size1 += 1;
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
                                        *Snd_S_Size.offset(IDS as isize) = size1;
                                        MPI_Isend(
                                            &raw mut size1 as *const ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDS,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut request,
                                        );
                                    }
                                } else {
                                    'port_c_scope_19251: {
                                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                                if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19191: {
                                        MPI_Recv(
                                            &raw mut size2 as *mut ::core::ffi::c_void,
                                            1 as ::core::ffi::c_int,
                                            MPI_INT,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        *Rcv_S_Size.offset(IDR as isize) = size2;
                                    }
                                } else {
                                    'port_c_scope_19192: {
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
                            'port_c_scope_19145: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_18538: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18542: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if ID != 0 as ::core::ffi::c_int {
                            'port_c_scope_18547: {
                                if *CGlobals::F_Snd_Num.offset(IDS as isize)
                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    != 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_18852: {
                                        size1 = *Snd_S_Size.offset(IDS as isize);
                                        tmp_array = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(size1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        num = 0 as ::core::ffi::c_int;
                                        'port_c_scope_18856: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                            {
                                                'port_c_scope_18889: {
                                                    Mc_AN = *(*CGlobals::Snd_MAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Gc_AN = *(*CGlobals::Snd_GAN
                                                        .offset(IDS as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_18894: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_18898: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_18902: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_18906: {
                                                                            'port_c_scope_18907: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_18911: {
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
                                            MPI_DOUBLE,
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
                                    'port_c_scope_18591: {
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
                                            MPI_DOUBLE,
                                            IDR,
                                            tag,
                                            CGlobals::mpi_comm_level1,
                                            &raw mut stat,
                                        );
                                        num = 0 as ::core::ffi::c_int;
                                        Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                            - 1 as ::core::ffi::c_int;
                                        'port_c_scope_18597: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                            {
                                                'port_c_scope_18609: {
                                                    Mc_AN += 1;
                                                    Gc_AN = *(*CGlobals::Rcv_GAN
                                                        .offset(IDR as isize))
                                                    .offset(n as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                    'port_c_scope_18614: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_18618: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Hwan as isize);
                                                                'port_c_scope_18622: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno1 {
                                                                        'port_c_scope_18626: {
                                                                            'port_c_scope_18627: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < tno2 {
                                                                                    'port_c_scope_18631: {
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
                                    'port_c_scope_18552: {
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
    My_TZ = 0.0f64;
    'port_c_scope_10462: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::Matomnum {
            'port_c_scope_18492: {
                Gc_AN = *CGlobals::M2G.offset(i as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                My_TZ = My_TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Allreduce(
        &raw mut My_TZ as *const ::core::ffi::c_void,
        &raw mut TZ as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        MPI_DOUBLE,
        MPI_SUM,
        CGlobals::mpi_comm_level1,
    );
    crate::port_openmp::parallel(&|| {
        // Original C2171 private bindings; the join precedes the original continuation.
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut wan: ::core::ffi::c_int = 0;
        let mut Anum: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut Gi: ::core::ffi::c_int = 0;
        let mut wanA: ::core::ffi::c_int = 0;
        let mut NUM: ::core::ffi::c_int = 0;
        let mut n2: ::core::ffi::c_int = 0;
        let mut S_DC: *mut *mut ::core::ffi::c_double =
            ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
        let mut H_DC: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
        let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
        let mut ig: ::core::ffi::c_int = 0;
        let mut ian: ::core::ffi::c_int = 0;
        let mut ih: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut kl: ::core::ffi::c_int = 0;
        let mut jg: ::core::ffi::c_int = 0;
        let mut jan: ::core::ffi::c_int = 0;
        let mut Bnum: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut P_min: ::core::ffi::c_int = 0;
        let mut l: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut j1: ::core::ffi::c_int = 0;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut k: ::core::ffi::c_int = 0;
        let mut jj1: ::core::ffi::c_int = 0;
        let mut k1: ::core::ffi::c_int = 0;
        let mut sum_r: ::core::ffi::c_double = 0.;
        let mut sum_i: ::core::ffi::c_double = 0.;
        let mut l1: ::core::ffi::c_int = 0;
        let mut sum1_r: ::core::ffi::c_double = 0.;
        let mut sum1_i: ::core::ffi::c_double = 0.;
        let mut sum2_r: ::core::ffi::c_double = 0.;
        let mut sum2_i: ::core::ffi::c_double = 0.;
        let mut ii1: ::core::ffi::c_int = 0;
        let mut NUM1: ::core::ffi::c_int = 0;
        let mut tno1: ::core::ffi::c_int = 0;
        let mut h_AN: ::core::ffi::c_int = 0;
        let mut Gh_AN: ::core::ffi::c_int = 0;
        let mut wanB: ::core::ffi::c_int = 0;
        let mut tno2: ::core::ffi::c_int = 0;
        'port_c_scope_10465: {
            OMPID = omp_get_thread_num();
            Nthrds = omp_get_num_threads();
            Nprocs = omp_get_num_procs();
            MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_14736: {
                Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_14748: {
                        dtime(&raw mut Stime_atom);
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        Anum = 1 as ::core::ffi::c_int;
                        'port_c_scope_14753: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_18325: {
                                    *MP.offset(i as isize) = Anum;
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Anum = Anum + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                        NUM = Anum - 1 as ::core::ffi::c_int;
                        n2 = 2 as ::core::ffi::c_int * NUM + 3 as ::core::ffi::c_int;
                        S_DC = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul((NUM + 2 as ::core::ffi::c_int) as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_14757: {
                            i = 0 as ::core::ffi::c_int;
                            while i < NUM + 2 as ::core::ffi::c_int {
                                'port_c_scope_18263: {
                                    let fresh7 = &raw mut *S_DC.offset(i as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (NUM + 2 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                i += 1;
                            }
                        }
                        H_DC = malloc(
                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut *mut dcomplex;
                        'port_c_scope_14759: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                'port_c_scope_18224: {
                                    let fresh8 = &raw mut *H_DC.offset(i as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                            .wrapping_mul(n2 as size_t),
                                    )
                                        as *mut dcomplex;
                                }
                                i += 1;
                            }
                        }
                        ko = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        M1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        C = malloc(
                            (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                .wrapping_mul(n2 as size_t),
                        ) as *mut *mut dcomplex;
                        'port_c_scope_14763: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                'port_c_scope_18162: {
                                    let fresh9 = &raw mut *C.offset(i as isize);
                                    *fresh9 = malloc(
                                        (::core::mem::size_of::<dcomplex>() as size_t)
                                            .wrapping_mul(n2 as size_t),
                                    )
                                        as *mut dcomplex;
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_14764: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_16950: {
                                    ig = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    ian =
                                        *CGlobals::Spe_Total_CNO.offset(
                                            *CGlobals::WhatSpecies.offset(ig as isize) as isize,
                                        );
                                    Anum = *MP.offset(i as isize);
                                    ih = *CGlobals::S_G2M.offset(ig as isize);
                                    'port_c_scope_16955: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j
                                            <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_16959: {
                                                kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize);
                                                jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(j as isize);
                                                jan = *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(jg as isize)
                                                        as isize,
                                                );
                                                Bnum = *MP.offset(j as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_16966: {
                                                        if SCF_iter <= 2 as ::core::ffi::c_int {
                                                            'port_c_scope_17960: {
                                                                'port_c_scope_17961: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_17965: {
                                                                            'port_c_scope_17966: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_17970: {
                                                                                        *(*S_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize) = *(*(*(*OLP0
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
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
                                                        if CGlobals::SO_switch
                                                            == 0 as ::core::ffi::c_int
                                                            && CGlobals::Hub_U_switch
                                                                == 0 as ::core::ffi::c_int
                                                            && CGlobals::Constraint_NCS_switch
                                                                == 0 as ::core::ffi::c_int
                                                            && CGlobals::Zeeman_NCS_switch
                                                                == 0 as ::core::ffi::c_int
                                                            && CGlobals::Zeeman_NCO_switch
                                                                == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_17228: {
                                                                'port_c_scope_17615: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_17619: {
                                                                            'port_c_scope_17620: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_17624: {
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize))
                                                                                        .i = 0.0f64;
                                                                                        (*(*H_DC.offset((Anum + m + NUM) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m + NUM) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .i = 0.0f64;
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .i = *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Bnum + n + NUM) as isize))
                                                                                        .offset((Anum + m) as isize))
                                                                                        .r = (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r;
                                                                                        (*(*H_DC.offset((Bnum + n + NUM) as isize))
                                                                                        .offset((Anum + m) as isize))
                                                                                        .i = -(*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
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
                                                            'port_c_scope_17229: {
                                                                'port_c_scope_17230: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_17234: {
                                                                            'port_c_scope_17235: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_17239: {
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n) as isize))
                                                                                        .i = *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m + NUM) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m + NUM) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .i = *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r = *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                        (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .i = *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize)
                                                                                        + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(ih as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize);
                                                                                        (*(*H_DC.offset((Bnum + n + NUM) as isize))
                                                                                        .offset((Anum + m) as isize))
                                                                                        .r = (*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
                                                                                        .r;
                                                                                        (*(*H_DC.offset((Bnum + n + NUM) as isize))
                                                                                        .offset((Anum + m) as isize))
                                                                                        .i = -(*(*H_DC.offset((Anum + m) as isize))
                                                                                        .offset((Bnum + n + NUM) as isize))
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
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_16967: {
                                                        if SCF_iter <= 2 as ::core::ffi::c_int {
                                                            'port_c_scope_17177: {
                                                                'port_c_scope_17178: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < ian {
                                                                        'port_c_scope_17182: {
                                                                            'port_c_scope_17183: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < jan {
                                                                                    'port_c_scope_17187: {
                                                                                        *(*S_DC.offset((Anum + m) as isize))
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
                                                        'port_c_scope_16969: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_16973: {
                                                                    'port_c_scope_16974: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_16978: {
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n)
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n)
                                                                                        as isize,
                                                                                ))
                                                                                .i = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .i = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .i = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*(*H_DC
                                                                                    .offset(
                                                                                    (Bnum + n + NUM)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .i = 0.0f64;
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
                                i += 1;
                            }
                        }
                        if SCF_iter <= 2 as ::core::ffi::c_int {
                            'port_c_scope_16650: {
                                Eigen_lapack(S_DC, ko, NUM, NUM);
                                P_min = 1 as ::core::ffi::c_int;
                                'port_c_scope_16721: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= NUM {
                                        'port_c_scope_16871: {
                                            if *ko.offset(l as isize) < OLP_eigen_cut {
                                                'port_c_scope_16874: {
                                                    P_min = l + 1 as ::core::ffi::c_int;
                                                    if 3 as ::core::ffi::c_int
                                                        <= CGlobals::level_stdout
                                                    {
                                                        'port_c_scope_16878: {
                                                            printf(
                                                            b"<DC>  Negative EV of OLP %2d %15.12f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            l,
                                                            *ko.offset(l as isize),
                                                        );
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        l += 1;
                                    }
                                }
                                *(*(*CGlobals::S12.offset(Mc_AN as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize) =
                                    P_min as ::core::ffi::c_double;
                                'port_c_scope_16723: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l < P_min {
                                        *M1.offset(l as isize) = 0.0f64;
                                        l += 1;
                                    }
                                }
                                'port_c_scope_16724: {
                                    l = P_min;
                                    while l <= NUM {
                                        *M1.offset(l as isize) =
                                            1.0f64 / sqrt(*ko.offset(l as isize));
                                        l += 1;
                                    }
                                }
                                'port_c_scope_16725: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= NUM {
                                        'port_c_scope_16729: {
                                            'port_c_scope_16730: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= NUM {
                                                    'port_c_scope_16734: {
                                                        *(*S_DC.offset(i1 as isize))
                                                            .offset(j1 as isize) = *(*S_DC
                                                            .offset(i1 as isize))
                                                        .offset(j1 as isize)
                                                            * *M1.offset(j1 as isize);
                                                        *(*(*CGlobals::S12
                                                            .offset(Mc_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(j1 as isize) = *(*S_DC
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
                            }
                        } else {
                            'port_c_scope_16651: {
                                P_min = *(*(*CGlobals::S12.offset(Mc_AN as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_int;
                                'port_c_scope_16653: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= NUM {
                                        'port_c_scope_16657: {
                                            'port_c_scope_16658: {
                                                j1 = 1 as ::core::ffi::c_int;
                                                while j1 <= NUM {
                                                    'port_c_scope_16662: {
                                                        *(*S_DC.offset(i1 as isize))
                                                            .offset(j1 as isize) =
                                                            *(*(*CGlobals::S12
                                                                .offset(Mc_AN as isize))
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
                            }
                        }
                        'port_c_scope_14766: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUM {
                                'port_c_scope_16572: {
                                    'port_c_scope_16573: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= NUM {
                                            'port_c_scope_16577: {
                                                tmp1 = *(*S_DC.offset(i1 as isize))
                                                    .offset(j1 as isize);
                                                tmp2 = *(*S_DC.offset(j1 as isize))
                                                    .offset(i1 as isize);
                                                *(*S_DC.offset(i1 as isize)).offset(j1 as isize) =
                                                    tmp2;
                                                *(*S_DC.offset(j1 as isize)).offset(i1 as isize) =
                                                    tmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_14767: {
                            j1 = P_min;
                            while j1 <= NUM {
                                'port_c_scope_16402: {
                                    'port_c_scope_16403: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= 1 as ::core::ffi::c_int {
                                            'port_c_scope_16407: {
                                                jj1 = 2 as ::core::ffi::c_int * j1 - P_min + k;
                                                k1 = k * NUM;
                                                'port_c_scope_16410: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= 2 as ::core::ffi::c_int * NUM {
                                                        'port_c_scope_16414: {
                                                            sum_r = 0.0f64;
                                                            sum_i = 0.0f64;
                                                            'port_c_scope_16417: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= NUM {
                                                                    'port_c_scope_16450: {
                                                                        l1 = k1 + l;
                                                                        sum_r += (*(*H_DC
                                                                            .offset(i1 as isize))
                                                                        .offset(l1 as isize))
                                                                        .r * *(*S_DC
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize);
                                                                        sum_i += (*(*H_DC
                                                                            .offset(i1 as isize))
                                                                        .offset(l1 as isize))
                                                                        .i * *(*S_DC
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize);
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*C.offset(jj1 as isize))
                                                                .offset(i1 as isize))
                                                            .r = sum_r;
                                                            (*(*C.offset(jj1 as isize))
                                                                .offset(i1 as isize))
                                                            .i = sum_i;
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j1 += 1;
                            }
                        }
                        'port_c_scope_14768: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= 2 as ::core::ffi::c_int * NUM {
                                'port_c_scope_16135: {
                                    'port_c_scope_16136: {
                                        i1 = P_min;
                                        while i1 <= NUM {
                                            'port_c_scope_16140: {
                                                sum1_r = 0.0f64;
                                                sum1_i = 0.0f64;
                                                sum2_r = 0.0f64;
                                                sum2_i = 0.0f64;
                                                'port_c_scope_16145: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= NUM {
                                                        'port_c_scope_16309: {
                                                            sum1_r += *(*S_DC.offset(i1 as isize))
                                                                .offset(l as isize)
                                                                * (*(*C.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .r;
                                                            sum1_i += *(*S_DC.offset(i1 as isize))
                                                                .offset(l as isize)
                                                                * (*(*C.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .i;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                'port_c_scope_16146: {
                                                    l = NUM + 1 as ::core::ffi::c_int;
                                                    while l <= 2 as ::core::ffi::c_int * NUM {
                                                        'port_c_scope_16233: {
                                                            l1 = l - NUM;
                                                            sum2_r += *(*S_DC.offset(i1 as isize))
                                                                .offset(l1 as isize)
                                                                * (*(*C.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .r;
                                                            sum2_i += *(*S_DC.offset(i1 as isize))
                                                                .offset(l1 as isize)
                                                                * (*(*C.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .i;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                ii1 = 2 as ::core::ffi::c_int * i1 - P_min;
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(ii1 as isize))
                                                .r = sum1_r;
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(ii1 as isize))
                                                .i = sum1_i;
                                                ii1 = 2 as ::core::ffi::c_int * i1 - P_min
                                                    + 1 as ::core::ffi::c_int;
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(ii1 as isize))
                                                .r = sum2_r;
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(ii1 as isize))
                                                .i = sum2_i;
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                                j1 += 1;
                            }
                        }
                        'port_c_scope_14769: {
                            i1 = P_min;
                            while i1 <= 2 as ::core::ffi::c_int * NUM {
                                'port_c_scope_16034: {
                                    'port_c_scope_16035: {
                                        j1 = P_min;
                                        while j1 <= 2 as ::core::ffi::c_int * NUM {
                                            'port_c_scope_16039: {
                                                (*(*C.offset(
                                                    (j1 - (P_min - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .offset(
                                                    (i1 - (P_min - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .r = (*(*H_DC.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r;
                                                (*(*C.offset(
                                                    (j1 - (P_min - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .offset(
                                                    (i1 - (P_min - 1 as ::core::ffi::c_int))
                                                        as isize,
                                                ))
                                                .i = (*(*H_DC.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        if Gc_AN == 1 as ::core::ffi::c_int {
                            'port_c_scope_16027: {}
                        }
                        NUM1 = 2 as ::core::ffi::c_int * NUM - (P_min - 1 as ::core::ffi::c_int);
                        EigenBand_lapack(C, ko, NUM1, NUM1, 1 as ::core::ffi::c_int);
                        'port_c_scope_14773: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUM1 {
                                'port_c_scope_15925: {
                                    'port_c_scope_15926: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= NUM1 {
                                            'port_c_scope_15930: {
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(i1 as isize))
                                                .r = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .r;
                                                (*(*H_DC.offset(j1 as isize))
                                                    .offset(i1 as isize))
                                                .i = (*(*C.offset(i1 as isize))
                                                    .offset(j1 as isize))
                                                .i;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_14774: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUM {
                                'port_c_scope_15844: {
                                    'port_c_scope_15845: {
                                        j1 = i1 + 1 as ::core::ffi::c_int;
                                        while j1 <= NUM {
                                            'port_c_scope_15849: {
                                                tmp1 = *(*S_DC.offset(i1 as isize))
                                                    .offset(j1 as isize);
                                                tmp2 = *(*S_DC.offset(j1 as isize))
                                                    .offset(i1 as isize);
                                                *(*S_DC.offset(i1 as isize)).offset(j1 as isize) =
                                                    tmp2;
                                                *(*S_DC.offset(j1 as isize)).offset(i1 as isize) =
                                                    tmp1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_14775: {
                            j1 = 1 as ::core::ffi::c_int;
                            while j1 <= NUM1 {
                                'port_c_scope_15669: {
                                    'port_c_scope_15670: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= 1 as ::core::ffi::c_int {
                                            'port_c_scope_15674: {
                                                'port_c_scope_15675: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= NUM {
                                                        'port_c_scope_15679: {
                                                            sum_r = 0.0f64;
                                                            sum_i = 0.0f64;
                                                            'port_c_scope_15682: {
                                                                l = P_min;
                                                                while l <= NUM {
                                                                    'port_c_scope_15729: {
                                                                        sum_r
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * (*(*H_DC.offset(j1 as isize))
                                                                                .offset(
                                                                                    (2 as ::core::ffi::c_int * (l - P_min)
                                                                                        + 1 as ::core::ffi::c_int + k) as isize,
                                                                                ))
                                                                                .r;
                                                                        sum_i
                                                                        += *(*S_DC.offset(i1 as isize)).offset(l as isize)
                                                                            * (*(*H_DC.offset(j1 as isize))
                                                                                .offset(
                                                                                    (2 as ::core::ffi::c_int * (l - P_min)
                                                                                        + 1 as ::core::ffi::c_int + k) as isize,
                                                                                ))
                                                                                .i;
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*C.offset(
                                                                (i1 + k * NUM) as isize,
                                                            ))
                                                            .offset(j1 as isize))
                                                            .r = sum_r;
                                                            (*(*C.offset(
                                                                (i1 + k * NUM) as isize,
                                                            ))
                                                            .offset(j1 as isize))
                                                            .i = sum_i;
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j1 += 1;
                            }
                        }
                        'port_c_scope_14776: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= 2 as ::core::ffi::c_int * NUM {
                                'port_c_scope_15641: {
                                    *(*EVal.offset(Mc_AN as isize))
                                        .offset((i1 - 1 as ::core::ffi::c_int) as isize) =
                                        1000.0f64;
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_14777: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= NUM1 {
                                'port_c_scope_15610: {
                                    *(*EVal.offset(Mc_AN as isize))
                                        .offset((i1 - 1 as ::core::ffi::c_int) as isize) =
                                        *ko.offset(i1 as isize);
                                }
                                i1 += 1;
                            }
                        }
                        wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_14780: {
                            i = 0 as ::core::ffi::c_int;
                            while i < tno1 {
                                'port_c_scope_14919: {
                                    'port_c_scope_14920: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_14924: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(h_AN as isize);
                                                'port_c_scope_14929: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno2 {
                                                        'port_c_scope_14933: {
                                                            'port_c_scope_14934: {
                                                                i1 = 1 as ::core::ffi::c_int;
                                                                while i1 <= NUM1 {
                                                                    'port_c_scope_14938: {
                                                                        (*(*(*(*(*(*Residues
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r + (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i
                                                                            + NUM)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r + (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i
                                                                            + NUM)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .r = (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r + (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i;
                                                                        (*(*(*(*(*(*Residues
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(
                                                                        (i1 - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .i = (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i - (*(*C.offset(
                                                                        (1 as ::core::ffi::c_int
                                                                            + i)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .i * (*(*C.offset(
                                                                        (Bnum + j + NUM) as isize,
                                                                    ))
                                                                    .offset(i1 as isize))
                                                                    .r;
                                                                        if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                        || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                                                                        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                                                                        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                                                                        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_14945: {
                                                                            (*(*(*(*(*(*Residues
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset((i1 - 1 as ::core::ffi::c_int) as isize))
                                                                                .i = (*(*C.offset((1 as ::core::ffi::c_int + i) as isize))
                                                                                .offset(i1 as isize))
                                                                                .r
                                                                                * (*(*C.offset((Bnum + j) as isize)).offset(i1 as isize)).i
                                                                                - (*(*C.offset((1 as ::core::ffi::c_int + i) as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .i
                                                                                    * (*(*C.offset((Bnum + j) as isize)).offset(i1 as isize)).r;
                                                                            (*(*(*(*(*(*Residues
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset((i1 - 1 as ::core::ffi::c_int) as isize))
                                                                                .i = (*(*C
                                                                                .offset((1 as ::core::ffi::c_int + i + NUM) as isize))
                                                                                .offset(i1 as isize))
                                                                                .r
                                                                                * (*(*C.offset((Bnum + j + NUM) as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .i
                                                                                - (*(*C
                                                                                    .offset((1 as ::core::ffi::c_int + i + NUM) as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .i
                                                                                    * (*(*C.offset((Bnum + j + NUM) as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .r;
                                                                        }
                                                                    }
                                                                    }
                                                                    i1 += 1;
                                                                }
                                                            }
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_14781: {
                            i = 0 as ::core::ffi::c_int;
                            while i < NUM + 2 as ::core::ffi::c_int {
                                'port_c_scope_14892: {
                                    free(*S_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(S_DC as *mut ::core::ffi::c_void);
                        'port_c_scope_14783: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                'port_c_scope_14862: {
                                    free(*H_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(H_DC as *mut ::core::ffi::c_void);
                        free(ko as *mut ::core::ffi::c_void);
                        free(M1 as *mut ::core::ffi::c_void);
                        'port_c_scope_14787: {
                            i = 0 as ::core::ffi::c_int;
                            while i < n2 {
                                'port_c_scope_14817: {
                                    free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
                                }
                                i += 1;
                            }
                        }
                        free(C as *mut ::core::ffi::c_void);
                        dtime(&raw mut Etime_atom);
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    }
                    Mc_AN += Nthrds;
                }
            }
            free(MP as *mut ::core::ffi::c_void);
        }
    });
    if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10902: {
            crate::port_openmp::parallel(&|| {
                // Original C2729 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tno1: ::core::ffi::c_int = 0;
                let mut i1: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tno2: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut tmp1: ::core::ffi::c_double = 0.;
                'port_c_scope_12010: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_14426: {
                        Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_14430: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_14435: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1
                                        < 2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize)
                                    {
                                        'port_c_scope_14639: {
                                            *(*PDOS_DC.offset(Mc_AN as isize))
                                                .offset(i1 as isize) = 0.0f64;
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_14436: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tno1 {
                                        'port_c_scope_14458: {
                                            'port_c_scope_14459: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_14463: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        'port_c_scope_14467: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_14471: {
                                                                    tmp1 = *(*(*(*OLP0
                                                                        .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                    'port_c_scope_14473: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < 2
                                                                            as ::core::ffi::c_int
                                                                            * *Msize.offset(
                                                                                Mc_AN as isize,
                                                                            )
                                                                        {
                                                                            'port_c_scope_14477: {
                                                                                *(*PDOS_DC.offset(Mc_AN as isize)).offset(i1 as isize)
                                                                                += ((*(*(*(*(*(*Residues
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .r
                                                                                    + (*(*(*(*(*(*Residues
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .r) * tmp1;
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                dtime(&raw mut Etime_atom);
                                *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                    Etime_atom - Stime_atom;
                            }
                            Mc_AN += Nthrds;
                        }
                    }
                }
            });
            po = 0 as ::core::ffi::c_int;
            loopN = 0 as ::core::ffi::c_int;
            ChemP_MAX = 25.0f64;
            ChemP_MIN = -25.0f64;
            loop {
                'port_c_scope_14106: {
                    CGlobals::ChemP = 0.50f64 * (ChemP_MAX + ChemP_MIN);
                    crate::port_openmp::parallel(&|| {
                        // Original C2786 private bindings; the join precedes the original continuation.
                        let mut OMPID: ::core::ffi::c_int = 0;
                        let mut Nthrds: ::core::ffi::c_int = 0;
                        let mut Nprocs: ::core::ffi::c_int = 0;
                        let mut Mc_AN: ::core::ffi::c_int = 0;
                        let mut Gc_AN: ::core::ffi::c_int = 0;
                        let mut i: ::core::ffi::c_int = 0;
                        let mut x: ::core::ffi::c_double = 0.;
                        let mut FermiF: ::core::ffi::c_double = 0.;
                        'port_c_scope_14119: {
                            OMPID = omp_get_thread_num();
                            Nthrds = omp_get_num_threads();
                            Nprocs = omp_get_num_procs();
                            *omp_tmp.offset(OMPID as isize) = 0.0f64;
                            'port_c_scope_14255: {
                                Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_14259: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        'port_c_scope_14261: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 2 as ::core::ffi::c_int
                                                * *Msize.offset(Mc_AN as isize)
                                            {
                                                'port_c_scope_14265: {
                                                    x = (*(*EVal.offset(Mc_AN as isize))
                                                        .offset(i as isize)
                                                        - CGlobals::ChemP)
                                                        * CGlobals::Beta;
                                                    if x <= -max_x {
                                                        x = -max_x;
                                                    }
                                                    if max_x <= x {
                                                        x = max_x;
                                                    }
                                                    FermiF = 1.0f64 / (1.0f64 + exp(x));
                                                    *omp_tmp.offset(OMPID as isize) += FermiF
                                                        * *(*PDOS_DC.offset(Mc_AN as isize))
                                                            .offset(i as isize);
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    Mc_AN += Nthrds;
                                }
                            }
                        }
                    });
                    My_Num_State = 0.0f64;
                    'port_c_scope_14121: {
                        ompi = 0 as ::core::ffi::c_int;
                        while ompi < Nthrds0 {
                            'port_c_scope_14230: {
                                My_Num_State += *omp_tmp.offset(ompi as isize);
                            }
                            ompi += 1;
                        }
                    }
                    MPI_Barrier(CGlobals::mpi_comm_level1);
                    MPI_Allreduce(
                        &raw mut My_Num_State as *const ::core::ffi::c_void,
                        &raw mut Num_State as *mut ::core::ffi::c_void,
                        1 as ::core::ffi::c_int,
                        MPI_DOUBLE,
                        MPI_SUM,
                        CGlobals::mpi_comm_level1,
                    );
                    Dnum = TZ - Num_State - CGlobals::system_charge;
                    if 0.0f64 <= Dnum {
                        ChemP_MIN = CGlobals::ChemP;
                    } else {
                        ChemP_MAX = CGlobals::ChemP;
                    }
                    if fabs(Dnum) < 1.0e-11f64 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    if myid == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_14132: {
                            printf(
                                b"ChemP=%15.12f TZ=%15.12f Num_state=%15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::ChemP,
                                TZ,
                                Num_State,
                            );
                        }
                    }
                    loopN += 1;
                }
                if !(po == 0 as ::core::ffi::c_int && loopN < 1000 as ::core::ffi::c_int) {
                    break;
                }
            }
            My_Eele0[0 as ::core::ffi::c_int as usize] = 0.0f64;
            My_Eele0[1 as ::core::ffi::c_int as usize] = 0.0f64;
            crate::port_openmp::parallel(&|| {
                // Original C2843 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut x: ::core::ffi::c_double = 0.;
                let mut FermiF: ::core::ffi::c_double = 0.;
                'port_c_scope_12018: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    *omp_tmp.offset(OMPID as isize) = 0.0f64;
                    'port_c_scope_13938: {
                        Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_13942: {
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                'port_c_scope_13944: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < 2 as ::core::ffi::c_int
                                        * *Msize.offset(Mc_AN as isize)
                                    {
                                        'port_c_scope_13948: {
                                            x = (*(*EVal.offset(Mc_AN as isize))
                                                .offset(i as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            *omp_tmp.offset(OMPID as isize) += FermiF
                                                * *(*EVal.offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                * *(*PDOS_DC.offset(Mc_AN as isize))
                                                    .offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                            Mc_AN += Nthrds;
                        }
                    }
                }
            });
            'port_c_scope_12019: {
                ompi = 0 as ::core::ffi::c_int;
                while ompi < Nthrds0 {
                    'port_c_scope_13911: {
                        My_Eele0[0 as ::core::ffi::c_int as usize] +=
                            *omp_tmp.offset(ompi as isize);
                    }
                    ompi += 1;
                }
            }
            *Eele0.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *Eele0.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                (&raw mut My_Eele0 as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele0.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            MPI_Allreduce(
                (&raw mut My_Eele0 as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            'port_c_scope_12025: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_13545: {
                        'port_c_scope_13546: {
                            Mc_AN = 1 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_13550: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    'port_c_scope_13554: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_13558: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                'port_c_scope_13562: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_13676: {
                                                            'port_c_scope_13677: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tno2 {
                                                                    'port_c_scope_13681: {
                                                                        *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize))
                                                                            .offset(j as isize) = 0.0f64;
                                                                        *(*(*(*(*EDM.offset(spin as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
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
                                                if (CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                    || CGlobals::Hub_U_switch
                                                        == 1 as ::core::ffi::c_int
                                                    || 1 as ::core::ffi::c_int
                                                        <= CGlobals::Constraint_NCS_switch
                                                    || CGlobals::Zeeman_NCS_switch
                                                        == 1 as ::core::ffi::c_int
                                                    || CGlobals::Zeeman_NCO_switch
                                                        == 1 as ::core::ffi::c_int)
                                                    && spin == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13565: {
                                                        'port_c_scope_13566: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_13570: {
                                                                    'port_c_scope_13571: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_13575: {
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = 0.0f64;
                                                                                *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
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
                    spin += 1;
                }
            }
            crate::port_openmp::parallel(&|| {
                // Original C2927 private bindings; the join precedes the original continuation.
                let mut OMPID: ::core::ffi::c_int = 0;
                let mut Nthrds: ::core::ffi::c_int = 0;
                let mut Nprocs: ::core::ffi::c_int = 0;
                let mut Mc_AN: ::core::ffi::c_int = 0;
                let mut Stime_atom: ::core::ffi::c_double = 0.;
                let mut Gc_AN: ::core::ffi::c_int = 0;
                let mut wanA: ::core::ffi::c_int = 0;
                let mut tno1: ::core::ffi::c_int = 0;
                let mut i1: ::core::ffi::c_int = 0;
                let mut x: ::core::ffi::c_double = 0.;
                let mut FermiF: ::core::ffi::c_double = 0.;
                let mut h_AN: ::core::ffi::c_int = 0;
                let mut Gh_AN: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tno2: ::core::ffi::c_int = 0;
                let mut i: ::core::ffi::c_int = 0;
                let mut j: ::core::ffi::c_int = 0;
                let mut tmp1: ::core::ffi::c_double = 0.;
                let mut Etime_atom: ::core::ffi::c_double = 0.;
                'port_c_scope_12026: {
                    OMPID = omp_get_thread_num();
                    Nthrds = omp_get_num_threads();
                    Nprocs = omp_get_num_procs();
                    'port_c_scope_12795: {
                        Mc_AN = 1 as ::core::ffi::c_int + OMPID;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_12819: {
                                dtime(&raw mut Stime_atom);
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                'port_c_scope_12824: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1
                                        < 2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize)
                                    {
                                        'port_c_scope_12828: {
                                            x = (*(*EVal.offset(Mc_AN as isize))
                                                .offset(i1 as isize)
                                                - CGlobals::ChemP)
                                                * CGlobals::Beta;
                                            if x <= -max_x {
                                                x = -max_x;
                                            }
                                            if max_x <= x {
                                                x = max_x;
                                            }
                                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                                            'port_c_scope_12833: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_12837: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        wanB = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(wanB as isize);
                                                        'port_c_scope_12841: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_12845: {
                                                                    'port_c_scope_12846: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_12850: {
                                                                                tmp1 = FermiF
                                                                                * (*(*(*(*(*(*Residues
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .r;
                                                                                *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                += tmp1
                                                                                    * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                                tmp1 = FermiF
                                                                                * (*(*(*(*(*(*Residues
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .r;
                                                                                *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                += tmp1
                                                                                    * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                                tmp1 = FermiF
                                                                                * (*(*(*(*(*(*Residues
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .r;
                                                                                *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                += tmp1
                                                                                    * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                                tmp1 = FermiF
                                                                                * (*(*(*(*(*(*Residues
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .i;
                                                                                *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize) += tmp1;
                                                                                *(*(*(*(*EDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize)
                                                                                += tmp1
                                                                                    * *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize);
                                                                                if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                                                                                || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                                                                                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                                                                                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                                                                                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
                                                                            {
                                                                                'port_c_scope_12865: {
                                                                                    *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize)
                                                                                        += FermiF
                                                                                            * (*(*(*(*(*(*Residues
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .i;
                                                                                    *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize)
                                                                                        += FermiF
                                                                                            * (*(*(*(*(*(*Residues
                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .i;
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
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            Mc_AN += Nthrds;
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    // Original C2992-C2992 race on shared time_per_atom: only these original statements are serialized.
                    crate::port_openmp::port_critical(|| {
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    });
                }
            });
            My_Eele1[0 as ::core::ffi::c_int as usize] = 0.0f64;
            'port_c_scope_12028: {
                MA_AN = 1 as ::core::ffi::c_int;
                while MA_AN <= CGlobals::Matomnum {
                    'port_c_scope_12127: {
                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        'port_c_scope_12131: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                'port_c_scope_12135: {
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(j as isize);
                                    wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                    tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Constraint_NCS_switch
                                            == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                                        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12141: {
                                            'port_c_scope_12477: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12481: {
                                                        'port_c_scope_12482: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12486: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize);
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_12142: {
                                            'port_c_scope_12143: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < tnoA {
                                                    'port_c_scope_12147: {
                                                        'port_c_scope_12148: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < tnoB {
                                                                'port_c_scope_12152: {
                                                                    My_Eele1[0 as ::core::ffi::c_int as usize]
                                                                        += *(*(*(*(*CDM.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(MA_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize))
                                                                            .offset(l as isize)
                                                                            * *(*(*(*(*Hks.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + *(*(*(*(*CDM.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - *(*(*(*(*(*CGlobals::iDM.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(MA_AN as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize)
                                                                                * *(*(*(*(*ImNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            + 2.0f64
                                                                                * *(*(*(*(*CDM.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * *(*(*(*(*Hks.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                            - 2.0f64
                                                                                * *(*(*(*(*CDM.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                * (*(*(*(*(*Hks.offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset(MA_AN as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize)
                                                                                    + *(*(*(*(*ImNL.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(j as isize))
                                                                                        .offset(k as isize))
                                                                                        .offset(l as isize));
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    MA_AN += 1;
                }
            }
            *Eele1.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
            *Eele1.offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
            MPI_Barrier(CGlobals::mpi_comm_level1);
            MPI_Allreduce(
                (&raw mut My_Eele1 as *mut ::core::ffi::c_double)
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double as *const ::core::ffi::c_void,
                Eele1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double
                    as *mut ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                MPI_DOUBLE,
                MPI_SUM,
                CGlobals::mpi_comm_level1,
            );
            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
                'port_c_scope_12035: {
                    printf(
                        b"Eele0=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *Eele0.offset(0 as ::core::ffi::c_int as isize),
                    );
                    printf(
                        b"Eele1=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *Eele1.offset(0 as ::core::ffi::c_int as isize),
                    );
                }
            }
        }
    } else if strcasecmp(mode, b"dos\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_10905: {
            Save_DOS_NonCol(Residues, OLP0, EVal, Msize);
        }
    }
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_iHNL_Size as *mut ::core::ffi::c_void);
    free(Rcv_iHNL_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
    free(Msize as *mut ::core::ffi::c_void);
    'port_c_scope_10474: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_10832: {
                free(*EVal.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(EVal as *mut ::core::ffi::c_void);
    'port_c_scope_10476: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 3 as ::core::ffi::c_int {
            'port_c_scope_10562: {
                'port_c_scope_10563: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_10579: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_10759: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        1 as ::core::ffi::c_int;
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_10760: {
                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                            }
                            'port_c_scope_10581: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_10600: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_10703: {
                                                tno2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_10704: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                            }
                                        }
                                        'port_c_scope_10602: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_10626: {
                                                    'port_c_scope_10627: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_10655: {
                                                                free(
                                                                    *(*(*(*(*Residues
                                                                        .offset(spin as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*Residues.offset(spin as isize))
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
                                            *(*(*Residues.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(*(*Residues.offset(spin as isize)).offset(Mc_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        Mc_AN += 1;
                    }
                }
                free(*Residues.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Residues as *mut ::core::ffi::c_void);
    'port_c_scope_10478: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_10530: {
                free(*PDOS_DC.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(PDOS_DC as *mut ::core::ffi::c_void);
    free(omp_tmp as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    firsttime = 0 as ::core::ffi::c_int;
    return time0;
}
unsafe extern "C" fn Save_DOS_Col(
    mut Residues: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVal: *mut *mut *mut ::core::ffi::c_double,
    mut Msize: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_eig: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file_ev: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_23577: {
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig == NULL.cast() {
                'port_c_scope_23581: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    sprintf(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp_ev = fopen(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_ev == NULL.cast() {
        'port_c_scope_23538: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_22944: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_23225: {
                'port_c_scope_23226: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_23230: {
                            dtime(&raw mut Stime_atom);
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            fprintf(
                                fp_ev,
                                b"<AN%dAN%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            fprintf(
                                fp_ev,
                                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *Msize.offset(Mc_AN as isize),
                            );
                            'port_c_scope_23237: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 < *Msize.offset(Mc_AN as isize) {
                                    'port_c_scope_23276: {
                                        fprintf(
                                            fp_ev,
                                            b"%4d  %10.6f  \0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i1,
                                            *(*(*EVal.offset(spin as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(i1 as isize),
                                        );
                                        'port_c_scope_23278: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_23290: {
                                                    sum = 0.0f64;
                                                    'port_c_scope_23292: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_23308: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno2 = *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize);
                                                                'port_c_scope_23312: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tno2 {
                                                                        'port_c_scope_23316: {
                                                                            sum
                                                                                += *(*(*(*(*(*Residues.offset(spin as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(i1 as isize)
                                                                                    * *(*(*(*OLP0.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp_ev,
                                                        b"%8.5f\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        sum,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp_ev,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                    i1 += 1;
                                }
                            }
                            fprintf(
                                fp_ev,
                                b"AN%dAN%d>\n\0" as *const u8 as *const ::core::ffi::c_char,
                                Gc_AN,
                                spin,
                            );
                            dtime(&raw mut Etime_atom);
                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                Etime_atom - Stime_atom;
                        }
                        Mc_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_22974: {
            fprintf(
                fp_eig,
                b"mode        5\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      0\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"Nspin       %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::SpinP_switch,
            );
            fprintf(
                fp_eig,
                b"Erange      %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize],
                CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize],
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
            'port_c_scope_22981: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_23140: {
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
            'port_c_scope_22985: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_23091: {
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
            'port_c_scope_22990: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_23012: {
                        'port_c_scope_23013: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_23025: {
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
        }
    }
    if myid == Host_ID {
        'port_c_scope_22958: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
        }
    }
    if !fp_ev.is_null() {
        fclose(fp_ev);
    }
}
unsafe extern "C" fn Save_DOS_NonCol(
    mut Residues: *mut *mut *mut *mut *mut *mut dcomplex,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut EVal: *mut *mut ::core::ffi::c_double,
    mut Msize: *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut SDup: ::core::ffi::c_double = 0.;
    let mut SDdn: ::core::ffi::c_double = 0.;
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut theta: ::core::ffi::c_double = 0.;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut sit: ::core::ffi::c_double = 0.;
    let mut cot: ::core::ffi::c_double = 0.;
    let mut sip: ::core::ffi::c_double = 0.;
    let mut cop: ::core::ffi::c_double = 0.;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_eig: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file_ev: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_eig: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_ev: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_11933: {
            sprintf(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"%s%s.Dos.val\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp_eig = fopen(
                &raw mut file_eig as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_eig == NULL.cast() {
                'port_c_scope_11937: {
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_eig as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    sprintf(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"%s%s.Dos.vec%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        myid,
    );
    fp_ev = fopen(
        &raw mut file_ev as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_ev == NULL.cast() {
        'port_c_scope_11889: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_ev as *mut ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_10943: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11286: {
                dtime(&raw mut Stime_atom);
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wanA = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                theta = *CGlobals::Angle0_Spin.offset(Gc_AN as isize);
                phi = *CGlobals::Angle1_Spin.offset(Gc_AN as isize);
                sit = sin(theta);
                cot = cos(theta);
                sip = sin(phi);
                cop = cos(phi);
                fprintf(
                    fp_ev,
                    b"<AN%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Gc_AN,
                );
                fprintf(
                    fp_ev,
                    b"%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize),
                    2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize),
                );
                'port_c_scope_11299: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < 2 as ::core::ffi::c_int * *Msize.offset(Mc_AN as isize) {
                        'port_c_scope_11336: {
                            fprintf(
                                fp_ev,
                                b"%4d  %10.6f %10.6f \0" as *const u8 as *const ::core::ffi::c_char,
                                i1,
                                *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize),
                                *(*EVal.offset(Mc_AN as isize)).offset(i1 as isize),
                            );
                            'port_c_scope_11338: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_11350: {
                                        Re11 = 0.0f64;
                                        Re22 = 0.0f64;
                                        Re12 = 0.0f64;
                                        Im12 = 0.0f64;
                                        'port_c_scope_11355: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                                'port_c_scope_11450: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    'port_c_scope_11454: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_11458: {
                                                                Re11 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Re22 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Re12 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .r * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                                Im12 += (*(*(*(*(*(*Residues
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .i * *(*(*(*OLP0
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        tmp1 = 0.5f64 * (Re11 + Re22);
                                        tmp2 = 0.5f64 * cot * (Re11 - Re22);
                                        tmp3 = (Re12 * cop - Im12 * sip) * sit;
                                        SDup = tmp1 + tmp2 + tmp3;
                                        SDdn = tmp1 - tmp2 - tmp3;
                                        fprintf(
                                            fp_ev,
                                            b"%8.5f %8.5f \0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            SDup,
                                            SDdn,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            fprintf(fp_ev, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        i1 += 1;
                    }
                }
                fprintf(
                    fp_ev,
                    b"AN%d>\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Gc_AN,
                );
                dtime(&raw mut Etime_atom);
                *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
            }
            Mc_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_10975: {
            fprintf(
                fp_eig,
                b"mode        5\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_eig,
                b"NonCol      1\n\0" as *const u8 as *const ::core::ffi::c_char,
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
                b"atomnum     %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            fprintf(
                fp_eig,
                b"<WhatSpecies\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_10982: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11200: {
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
            'port_c_scope_10986: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11149: {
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
            'port_c_scope_10991: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_11067: {
                        'port_c_scope_11068: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= MaxL {
                                'port_c_scope_11081: {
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
            'port_c_scope_10995: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11009: {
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
        }
    }
    if myid == Host_ID {
        'port_c_scope_10958: {
            if !fp_eig.is_null() {
                fclose(fp_eig);
            }
        }
    }
    if !fp_ev.is_null() {
        fclose(fp_ev);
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
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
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
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Ucs: ::core::ffi::c_double;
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
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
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
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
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
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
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
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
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
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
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
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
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
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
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
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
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
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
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

pub const YOUSO10: ::core::ffi::c_int = 500;
