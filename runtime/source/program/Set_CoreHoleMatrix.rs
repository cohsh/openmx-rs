// Original source: source/Set_CoreHoleMatrix.c.
// /**********************************************************************
//   Set_CoreHoleMatrix.c:
//
//      Set_CoreHoleMatrix.c is a subroutine to calculate matrix elements
//      to create a core hole by penalizing the occupation to a target state.
//
//   Log of Set_CoreHoleMatrix.c:
//
//      11/May/2016  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn dampingF(rcut: ::core::ffi::c_double, r: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);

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

pub const measure_time: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
#[no_mangle]
pub unsafe extern "C" fn Set_CoreHoleMatrix(
    mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kg: ::core::ffi::c_int = 0;
    let mut wakg: ::core::ffi::c_int = 0;
    let mut jg0: ::core::ffi::c_int = 0;
    let mut Mj_AN0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut Mj_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut Snd_OLP_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_OLP_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Original_Mc_AN: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut rcutA: ::core::ffi::c_double = 0.;
    let mut rcutB: ::core::ffi::c_double = 0.;
    let mut rcut: ::core::ffi::c_double = 0.;
    let mut dmp: ::core::ffi::c_double = 0.;
    let mut rs: ::core::ffi::c_double = 0.;
    let mut rs2: ::core::ffi::c_double = 0.;
    let mut rs4: ::core::ffi::c_double = 0.;
    let mut rs5: ::core::ffi::c_double = 0.;
    let mut rs6: ::core::ffi::c_double = 0.;
    let mut al: ::core::ffi::c_double = 0.;
    let mut fac2: ::core::ffi::c_double = 0.;
    let mut fac: ::core::ffi::c_double = 0.;
    let mut lx: ::core::ffi::c_double = 0.;
    let mut ly: ::core::ffi::c_double = 0.;
    let mut lz: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut time1: ::core::ffi::c_double = 0.;
    let mut time2: ::core::ffi::c_double = 0.;
    let mut time3: ::core::ffi::c_double = 0.;
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut NLH: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Stime_atom: ::core::ffi::c_double = 0.;
    let mut Etime_atom: ::core::ffi::c_double = 0.;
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
    let mut OneD_Nloop: ::core::ffi::c_int = 0;
    let mut OneD2Mc_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut OneD2h_AN: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    dtime(&raw mut TStime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_11440: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_26813: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_26816: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_26820: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            r = *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(h_AN as isize);
                            if h_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_26827: {
                                    'port_c_scope_27254: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                            'port_c_scope_27258: {
                                                'port_c_scope_27259: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Total_NO
                                                        .offset(Hwan as isize)
                                                    {
                                                        'port_c_scope_27263: {
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::OLP.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::OLP.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::OLP.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) =
                                                                *(*(*(*(*CGlobals::OLP.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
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
                            } else {
                                'port_c_scope_26828: {
                                    lx = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        / r;
                                    ly = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        / r;
                                    lz = (*(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz.offset(Gh_AN as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::atv.offset(Rn as isize))
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        / r;
                                    fac = 1.0f64;
                                    fac2 = 0.0f64;
                                    'port_c_scope_26834: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                            'port_c_scope_26838: {
                                                'port_c_scope_26839: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Total_NO
                                                        .offset(Hwan as isize)
                                                    {
                                                        'port_c_scope_26843: {
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = fac
                                                                * *(*(*(*(*CGlobals::OLP
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = fac2
                                                                * lx
                                                                * *(*(*(*(*CGlobals::OLP
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                + fac
                                                                    * *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = fac2
                                                                * ly
                                                                * *(*(*(*(*CGlobals::OLP
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                + fac
                                                                    * *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            *(*(*(*(*CGlobals::OLP_CH.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize) = fac2
                                                                * lz
                                                                * *(*(*(*(*CGlobals::OLP
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                + fac
                                                                    * *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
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
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_11442: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_26769: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_26771: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_26775: {
                            OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    OneD2Mc_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    OneD2h_AN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((OneD_Nloop + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    OneD_Nloop = 0 as ::core::ffi::c_int;
    'port_c_scope_11446: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_26679: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_26681: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_26685: {
                            *OneD2Mc_AN.offset(OneD_Nloop as isize) = Mc_AN;
                            *OneD2h_AN.offset(OneD_Nloop as isize) = h_AN;
                            OneD_Nloop += 1;
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }

    NLH = malloc((::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t))
        as *mut *mut *mut dcomplex;
    'port_c_scope_11450: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_26588: {
                let fresh0 = &raw mut *NLH.offset(k as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut dcomplex;
                'port_c_scope_26590: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_26594: {
                            let fresh1 = &raw mut *(*NLH.offset(k as isize)).offset(i as isize);
                            *fresh1 =
                                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                        as size_t,
                                )) as *mut dcomplex;
                        }
                        i += 1;
                    }
                }
            }
            k += 1;
        }
    }
    Snd_OLP_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_OLP_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_11453: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_26538: {
                *CGlobals::F_Snd_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
                *CGlobals::F_Rcv_Num_WK.offset(ID as isize) = 0 as ::core::ffi::c_int;
            }
            ID += 1;
        }
    }
    loop {
        'port_c_scope_24914: {
            'port_c_scope_24920: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_26242: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_26332: {
                                size1 = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_26348: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_26384: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            size1 += tno1 * tno2;
                                        }
                                        h_AN += 1;
                                    }
                                }
                                *Snd_OLP_Size.offset(IDS as isize) = size1;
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
                            'port_c_scope_26333: {
                                *Snd_OLP_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            'port_c_scope_26273: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    MPI_INT,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_OLP_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_26274: {
                                *Rcv_OLP_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    ID += 1;
                }
            }
            'port_c_scope_24921: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_25043: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_25976: {
                                size1 = *Snd_OLP_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                n = *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                Mc_AN =
                                    *(*CGlobals::Snd_MAN.offset(IDS as isize)).offset(n as isize);
                                Gc_AN =
                                    *(*CGlobals::Snd_GAN.offset(IDS as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_25985: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_26018: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            'port_c_scope_26022: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_26026: {
                                                        'port_c_scope_26027: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_26031: {
                                                                    *tmp_array
                                                                        .offset(num as isize) =
                                                                        *(*(*(*(*CGlobals::OLP_CH.offset(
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
                                        h_AN += 1;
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
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            'port_c_scope_25093: {
                                size2 = *Rcv_OLP_Size.offset(IDR as isize);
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
                                n = *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                Original_Mc_AN = *CGlobals::F_TopMAN.offset(IDR as isize) + n;
                                Gc_AN =
                                    *(*CGlobals::Rcv_GAN.offset(IDR as isize)).offset(n as isize);
                                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                tno1 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                'port_c_scope_25103: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_25749: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                            tno2 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            'port_c_scope_25753: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno1 {
                                                    'port_c_scope_25757: {
                                                        'port_c_scope_25758: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < tno2 {
                                                                'port_c_scope_25762: {
                                                                    *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as isize))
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
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                                'port_c_scope_25105: {
                                    Mc_AN = 1 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_25116: {
                                            dtime(&raw mut Stime_atom);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                            rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                                            n = *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                            jg = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            'port_c_scope_25124: {
                                                j0 = 0 as ::core::ffi::c_int;
                                                while j0 <= fan {
                                                    'port_c_scope_25149: {
                                                        jg0 = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(j0 as isize);
                                                        Mj_AN0 =
                                                            *CGlobals::F_G2M.offset(jg0 as isize);
                                                        po = 0 as ::core::ffi::c_int;
                                                        if Original_Mc_AN == Mj_AN0 {
                                                            'port_c_scope_25624: {
                                                                po = 1 as ::core::ffi::c_int;
                                                                j = j0;
                                                            }
                                                        }
                                                        if po == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_25156: {
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(jg as isize);
                                                                rcutB = *CGlobals::Spe_Atom_Cut1
                                                                    .offset(Hwan as isize);
                                                                rcut = rcutA + rcutB;
                                                                'port_c_scope_25160: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m
                                                                        < *CGlobals::Spe_Total_NO
                                                                            .offset(Cwan as isize)
                                                                    {
                                                                        'port_c_scope_25466: {
                                                                            'port_c_scope_25467: {
                                                                                n = 0 as ::core::ffi::c_int;
                                                                                while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                    'port_c_scope_25471: {
                                                                                        (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .r = 0.0f64;
                                                                                        (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                        (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                        (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize))
                                                                                            .i = 0.0f64;
                                                                                    }
                                                                                    n += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        m += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_25161: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k <= fan {
                                                                        'port_c_scope_25383: {
                                                                            kg = *(*CGlobals::natn
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                            .offset(k as isize);
                                                                            wakg = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    kg as isize,
                                                                                );
                                                                            kl = *(*(*CGlobals::RMI1
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                ))
                                                                            .offset(j as isize))
                                                                            .offset(k as isize);
                                                                            if 0 as ::core::ffi::c_int <= kl {
                                                                                'port_c_scope_25389: {
                                                                                    Multiply_OLP(
                                                                                        Mc_AN,
                                                                                        CGlobals::Matomnum + 1 as ::core::ffi::c_int,
                                                                                        k,
                                                                                        kl,
                                                                                        Cwan,
                                                                                        Hwan,
                                                                                        wakg,
                                                                                        NLH,
                                                                                    );
                                                                                }
                                                                            }
                                                                        }
                                                                        k += 1;
                                                                    }
                                                                }
                                                                dmp = dampingF(
                                                                    rcut,
                                                                    *(*CGlobals::Dis
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(j as isize),
                                                                );
                                                                'port_c_scope_25163: {
                                                                    p = 0 as ::core::ffi::c_int;
                                                                    while p < CGlobals::List_YOUSO[5
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                    {
                                                                        'port_c_scope_25167: {
                                                                            'port_c_scope_25168: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                                                                    'port_c_scope_25172: {
                                                                                        'port_c_scope_25173: {
                                                                                            j1 = 0 as ::core::ffi::c_int;
                                                                                            while j1 < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                                                                                'port_c_scope_25177: {
                                                                                                    *(*(*(*(*HCH.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                        .offset(j as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(j1 as isize) = dmp
                                                                                                        * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                            .offset(j1 as isize))
                                                                                                            .r * CGlobals::F_CH_flag as ::core::ffi::c_double;
                                                                                                    if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_25181: {
                                                                                                            *(*(*(*(*CGlobals::iHCH.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(j as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset(j1 as isize) = dmp
                                                                                                                * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                                    .offset(j1 as isize))
                                                                                                                    .i * CGlobals::F_CH_flag as ::core::ffi::c_double;
                                                                                                            *(*(*(*(*CGlobals::iHNL.offset(p as isize)).offset(Mc_AN as isize))
                                                                                                                .offset(j as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset(j1 as isize)
                                                                                                                += dmp
                                                                                                                    * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                                                        .offset(j1 as isize))
                                                                                                                        .i * CGlobals::F_CH_flag as ::core::ffi::c_double;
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
                                                                        }
                                                                        p += 1;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    j0 += 1;
                                                }
                                            }
                                            dtime(&raw mut Etime_atom);
                                            *CGlobals::time_per_atom.offset(Gc_AN as isize) +=
                                                Etime_atom - Stime_atom;
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                let fresh2 = &raw mut *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                                *fresh2 += 1;
                            }
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            'port_c_scope_25050: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                                let fresh3 = &raw mut *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                                *fresh3 += 1;
                            }
                        }
                    }
                    ID += 1;
                }
            }
            po = 0 as ::core::ffi::c_int;
            'port_c_scope_24923: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_24927: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize)
                        {
                            po += *CGlobals::F_Snd_Num.offset(IDS as isize)
                                - *CGlobals::F_Snd_Num_WK.offset(IDS as isize);
                        }
                        if (0 as ::core::ffi::c_int)
                            < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize)
                        {
                            po += *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                - *CGlobals::F_Rcv_Num_WK.offset(IDR as isize);
                        }
                    }
                    ID += 1;
                }
            }
        }
        if !(po != 0 as ::core::ffi::c_int) {
            break;
        }
    }
    free(Rcv_OLP_Size as *mut ::core::ffi::c_void);
    free(Snd_OLP_Size as *mut ::core::ffi::c_void);
    'port_c_scope_11457: {
        k = 0 as ::core::ffi::c_int;
        while k < 3 as ::core::ffi::c_int {
            'port_c_scope_24848: {
                'port_c_scope_24849: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_24865: {
                            free(*(*NLH.offset(k as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*NLH.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(NLH as *mut ::core::ffi::c_void);
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_24823: {
            dtime(&raw mut etime);
            time2 = etime - stime;
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if measure_time != 0 as ::core::ffi::c_int {
        dtime(&raw mut stime);
    }

    crate::port_openmp::parallel(&|| 'port_c_scope_11462: {
        let mut OMPID: ::core::ffi::c_int = 0;
        let mut Nthrds: ::core::ffi::c_int = 0;
        let mut Nprocs: ::core::ffi::c_int = 0;
        let mut Nloop: ::core::ffi::c_int = 0;
        let mut Mc_AN: ::core::ffi::c_int = 0;
        let mut j: ::core::ffi::c_int = 0;
        let mut Gc_AN: ::core::ffi::c_int = 0;
        let mut Cwan: ::core::ffi::c_int = 0;
        let mut fan: ::core::ffi::c_int = 0;
        let mut jg: ::core::ffi::c_int = 0;
        let mut i1: ::core::ffi::c_int = 0;
        let mut j1: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        let mut Mj_AN: ::core::ffi::c_int = 0;
        let mut Hwan: ::core::ffi::c_int = 0;
        let mut k: ::core::ffi::c_int = 0;
        let mut kg: ::core::ffi::c_int = 0;
        let mut wakg: ::core::ffi::c_int = 0;
        let mut kl: ::core::ffi::c_int = 0;
        let mut p: ::core::ffi::c_int = 0;
        let mut m: ::core::ffi::c_int = 0;
        let mut n: ::core::ffi::c_int = 0;
        let mut L: ::core::ffi::c_int = 0;
        let mut L1: ::core::ffi::c_int = 0;
        let mut L2: ::core::ffi::c_int = 0;
        let mut L3: ::core::ffi::c_int = 0;
        let mut rcutA: ::core::ffi::c_double = 0.;
        let mut rcutB: ::core::ffi::c_double = 0.;
        let mut rcut: ::core::ffi::c_double = 0.;
        let mut sum: ::core::ffi::c_double = 0.;
        let mut ene: ::core::ffi::c_double = 0.;
        let mut Stime_atom: ::core::ffi::c_double = 0.;
        let mut Etime_atom: ::core::ffi::c_double = 0.;
        let mut ene_m: ::core::ffi::c_double = 0.;
        let mut ene_p: ::core::ffi::c_double = 0.;
        let mut dmp: ::core::ffi::c_double = 0.;
        let mut tmp0: ::core::ffi::c_double = 0.;
        let mut tmp1: ::core::ffi::c_double = 0.;
        let mut tmp2: ::core::ffi::c_double = 0.;
        let mut tmp3: ::core::ffi::c_double = 0.;
        let mut tmp4: ::core::ffi::c_double = 0.;
        let mut tmp5: ::core::ffi::c_double = 0.;
        let mut tmp6: ::core::ffi::c_double = 0.;
        let mut PFp: ::core::ffi::c_double = 0.;
        let mut PFm: ::core::ffi::c_double = 0.;
        let mut NLH: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
        let mut sum0: dcomplex = dcomplex { r: 0., i: 0. };
        let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
        let mut sum2: dcomplex = dcomplex { r: 0., i: 0. };
        NLH = malloc(
            (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(3 as size_t),
        ) as *mut *mut *mut dcomplex;
        'port_c_scope_11558: {
            k = 0 as ::core::ffi::c_int;
            while k < 3 as ::core::ffi::c_int {
                'port_c_scope_24714: {
                    let fresh4 = &raw mut *NLH.offset(k as isize);
                    *fresh4 = malloc(
                        (::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(
                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                        ),
                    ) as *mut *mut dcomplex;
                    'port_c_scope_24716: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                            'port_c_scope_24720: {
                                let fresh5 = &raw mut *(*NLH.offset(k as isize)).offset(i as isize);
                                *fresh5 = malloc(
                                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                                ) as *mut dcomplex;
                            }
                            i += 1;
                        }
                    }
                }
                k += 1;
            }
        }
        OMPID = omp_get_thread_num();
        Nthrds = omp_get_num_threads();
        Nprocs = omp_get_num_procs();
        'port_c_scope_11562: {
            Nloop = OMPID * OneD_Nloop / Nthrds;
            while Nloop < (OMPID + 1 as ::core::ffi::c_int) * OneD_Nloop / Nthrds {
                'port_c_scope_11630: {
                    dtime(&raw mut Stime_atom);
                    Mc_AN = *OneD2Mc_AN.offset(Nloop as isize);
                    j = *OneD2h_AN.offset(Nloop as isize);
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                    rcutA = *CGlobals::Spe_Atom_Cut1.offset(Cwan as isize);
                    jg = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(j as isize);
                    Mj_AN = *CGlobals::F_G2M.offset(jg as isize);
                    if Mj_AN <= CGlobals::Matomnum {
                        'port_c_scope_11664: {
                            Hwan = *CGlobals::WhatSpecies.offset(jg as isize);
                            rcutB = *CGlobals::Spe_Atom_Cut1.offset(Hwan as isize);
                            rcut = rcutA + rcutB;
                            'port_c_scope_11668: {
                                m = 0 as ::core::ffi::c_int;
                                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                                    'port_c_scope_24430: {
                                        'port_c_scope_24431: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize)
                                            {
                                                'port_c_scope_24435: {
                                                    (*(*(*NLH.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .r = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                    (*(*(*NLH.offset(
                                                        2 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(m as isize))
                                                    .offset(n as isize))
                                                    .i = 0.0f64;
                                                }
                                                n += 1;
                                            }
                                        }
                                    }
                                    m += 1;
                                }
                            }
                            'port_c_scope_11669: {
                                k = 0 as ::core::ffi::c_int;
                                while k <= fan {
                                    'port_c_scope_11892: {
                                        kg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(k as isize);
                                        wakg = *CGlobals::WhatSpecies.offset(kg as isize);
                                        kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_11898: {
                                                Multiply_OLP(
                                                    Mc_AN, Mj_AN, k, kl, Cwan, Hwan, wakg, NLH,
                                                );
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            dmp = dampingF(
                                rcut,
                                *(*CGlobals::Dis.offset(Gc_AN as isize)).offset(j as isize),
                            );
                            'port_c_scope_11671: {
                                p = 0 as ::core::ffi::c_int;
                                while p < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_11675: {
                                        'port_c_scope_11676: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < *CGlobals::Spe_Total_NO.offset(Cwan as isize)
                                            {
                                                'port_c_scope_11680: {
                                                    'port_c_scope_11681: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1
                                                            < *CGlobals::Spe_Total_NO
                                                                .offset(Hwan as isize)
                                                        {
                                                            'port_c_scope_11685: {
                                                                *(*(*(*(*HCH
                                                                    .offset(p as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(j as isize))
                                                                .offset(i1 as isize))
                                                                .offset(j1 as isize) =
                                                                    dmp * (*(*(*NLH
                                                                        .offset(p as isize))
                                                                    .offset(i1 as isize))
                                                                    .offset(j1 as isize))
                                                                    .r * CGlobals::F_CH_flag
                                                                        as ::core::ffi::c_double;
                                                                if CGlobals::SO_switch
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_11689: {
                                                                        *(*(*(*(*CGlobals::iHCH.offset(p as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset(j1 as isize) = dmp
                                                                            * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                .offset(j1 as isize))
                                                                                .i * CGlobals::F_CH_flag as ::core::ffi::c_double;
                                                                        *(*(*(*(*CGlobals::iHNL.offset(p as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(j as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset(j1 as isize)
                                                                            += dmp
                                                                                * (*(*(*NLH.offset(p as isize)).offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .i * CGlobals::F_CH_flag as ::core::ffi::c_double;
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
                                    }
                                    p += 1;
                                }
                            }
                        }
                    }
                    dtime(&raw mut Etime_atom);
                    crate::port_openmp::port_critical(|| {
                        *CGlobals::time_per_atom.offset(Gc_AN as isize) += Etime_atom - Stime_atom;
                    });
                }
                Nloop += 1;
            }
        }
        'port_c_scope_11563: {
            k = 0 as ::core::ffi::c_int;
            while k < 3 as ::core::ffi::c_int {
                'port_c_scope_11575: {
                    'port_c_scope_11576: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                            'port_c_scope_11592: {
                                free(*(*NLH.offset(k as isize)).offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(*NLH.offset(k as isize) as *mut ::core::ffi::c_void);
                }
                k += 1;
            }
        }
        free(NLH as *mut ::core::ffi::c_void);

        crate::port_openmp::port_barrier();
        crate::port_openmp_next::flush();
    });
    free(OneD2Mc_AN as *mut ::core::ffi::c_void);
    free(OneD2h_AN as *mut ::core::ffi::c_void);
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_11514: {
            dtime(&raw mut etime);
            time3 = etime - stime;
        }
    }
    if measure_time != 0 as ::core::ffi::c_int {
        'port_c_scope_11494: {
            printf(
                b"Set_Nonlocal: myid=%2d time2=%10.5f time3=%10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid,
                time2,
                time3,
            );
        }
    }

    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    return TEtime - TStime;
}
unsafe extern "C" fn Multiply_OLP(
    mut Mc_AN: ::core::ffi::c_int,
    mut Mj_AN: ::core::ffi::c_int,
    mut k: ::core::ffi::c_int,
    mut kl: ::core::ffi::c_int,
    mut Cwan: ::core::ffi::c_int,
    mut Hwan: ::core::ffi::c_int,
    mut wakg: ::core::ffi::c_int,
    mut NLH: *mut *mut *mut dcomplex,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut L1: ::core::ffi::c_int = 0;
    let mut L2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut target_spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut apply_flag: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut done_flag: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut penalty: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut penalty_value: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumMul: [::core::ffi::c_double; 2] = [0.; 2];
    let mut ene: ::core::ffi::c_double = 0.;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut d12_m12: ::core::ffi::c_double = 0.;
    let mut d12_p12: ::core::ffi::c_double = 0.;
    let mut d32_m12: ::core::ffi::c_double = 0.;
    let mut d32_p12: ::core::ffi::c_double = 0.;
    let mut d32_m32: ::core::ffi::c_double = 0.;
    let mut d32_p32: ::core::ffi::c_double = 0.;
    let mut d52_m12: ::core::ffi::c_double = 0.;
    let mut d52_p12: ::core::ffi::c_double = 0.;
    let mut d52_m32: ::core::ffi::c_double = 0.;
    let mut d52_p32: ::core::ffi::c_double = 0.;
    let mut d52_m52: ::core::ffi::c_double = 0.;
    let mut d52_p52: ::core::ffi::c_double = 0.;
    let mut d72_m12: ::core::ffi::c_double = 0.;
    let mut d72_p12: ::core::ffi::c_double = 0.;
    let mut d72_m32: ::core::ffi::c_double = 0.;
    let mut d72_p32: ::core::ffi::c_double = 0.;
    let mut d72_m52: ::core::ffi::c_double = 0.;
    let mut d72_p52: ::core::ffi::c_double = 0.;
    let mut d72_m72: ::core::ffi::c_double = 0.;
    let mut d72_p72: ::core::ffi::c_double = 0.;
    let mut sum0: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut sum2: dcomplex = dcomplex { r: 0., i: 0. };
    penalty = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11948: {
        i = 0 as ::core::ffi::c_int;
        while i < 2 as ::core::ffi::c_int {
            'port_c_scope_24334: {
                let fresh6 = &raw mut *penalty.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    penalty_value = CGlobals::base_core_hole_penalty_value - CGlobals::core_hole_state_ev;
    if *CGlobals::VPS_j_dependency.offset(wakg as isize) == 0 as ::core::ffi::c_int {
        'port_c_scope_11984: {
            'port_c_scope_23717: {
                m = 0 as ::core::ffi::c_int;
                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                    'port_c_scope_23721: {
                        'port_c_scope_23722: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                'port_c_scope_23726: {
                                    sumMul[0 as ::core::ffi::c_int as usize] = 0.0f64;
                                    sumMul[1 as ::core::ffi::c_int as usize] = 0.0f64;
                                    GA_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(k as isize);
                                    if GB_AN == CGlobals::Core_Hole_Atom {
                                        'port_c_scope_23733: {
                                            'port_c_scope_23734: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wakg as isize)
                                                {
                                                    'port_c_scope_24222: {
                                                        *(*penalty.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(i as isize) = 0.0f64;
                                                        *(*penalty.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(i as isize) = 0.0f64;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            L = 0 as ::core::ffi::c_int;
                                            'port_c_scope_23736: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(wakg as isize)
                                                {
                                                    'port_c_scope_23916: {
                                                        'port_c_scope_23917: {
                                                            mul = 0 as ::core::ffi::c_int;
                                                            while mul
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(wakg as isize))
                                                                .offset(l as isize)
                                                            {
                                                                'port_c_scope_23921: {
                                                                    apply_flag =
                                                                        0 as ::core::ffi::c_int;
                                                                    if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 0 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24027: {
                                                                            if CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int {
                                                                                target_spin = 0 as ::core::ffi::c_int;
                                                                            } else {
                                                                                target_spin = 1 as ::core::ffi::c_int;
                                                                            }
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"p\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 1 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24030: {
                                                                            if CGlobals::Core_Hole_J <= 3 as ::core::ffi::c_int {
                                                                                target_spin = 0 as ::core::ffi::c_int;
                                                                            } else {
                                                                                target_spin = 1 as ::core::ffi::c_int;
                                                                            }
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 2 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24033: {
                                                                            if CGlobals::Core_Hole_J <= 5 as ::core::ffi::c_int {
                                                                                target_spin = 0 as ::core::ffi::c_int;
                                                                            } else {
                                                                                target_spin = 1 as ::core::ffi::c_int;
                                                                            }
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 3 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_24036: {
                                                                            if CGlobals::Core_Hole_J <= 7 as ::core::ffi::c_int {
                                                                                target_spin = 0 as ::core::ffi::c_int;
                                                                            } else {
                                                                                target_spin = 1 as ::core::ffi::c_int;
                                                                            }
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    if apply_flag == 1 as ::core::ffi::c_int
                                                                        && CGlobals::Core_Hole_J == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23935: {
                                                                            'port_c_scope_23970: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i
                                                                                    < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_23974: {
                                                                                        *(*penalty.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset((L + i) as isize) = penalty_value;
                                                                                        *(*penalty.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset((L + i) as isize) = penalty_value;
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else if apply_flag == 1 as ::core::ffi::c_int {
                                                                        'port_c_scope_23938: {
                                                                            *(*penalty.offset(target_spin as isize))
                                                                                .offset(
                                                                                    (L
                                                                                        + (CGlobals::Core_Hole_J - 1 as ::core::ffi::c_int)
                                                                                            % (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int))
                                                                                        as isize,
                                                                                ) = penalty_value;
                                                                        }
                                                                    }
                                                                    L += 2 as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int;
                                                                }
                                                                mul += 1;
                                                            }
                                                        }
                                                    }
                                                    l += 1;
                                                }
                                            }
                                            'port_c_scope_23737: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Total_NO
                                                    .offset(wakg as isize)
                                                {
                                                    'port_c_scope_23782: {
                                                        sumMul[0 as ::core::ffi::c_int as usize] +=
                                                            *(*penalty.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize)
                                                                * *(*(*(*(*CGlobals::OLP_CH
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                * *(*(*(*(*CGlobals::OLP_CH
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(i as isize);
                                                        sumMul[1 as ::core::ffi::c_int as usize] +=
                                                            *(*penalty.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(i as isize)
                                                                * *(*(*(*(*CGlobals::OLP_CH
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mc_AN as isize))
                                                                .offset(k as isize))
                                                                .offset(m as isize))
                                                                .offset(i as isize)
                                                                * *(*(*(*(*CGlobals::OLP_CH
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(Mj_AN as isize))
                                                                .offset(kl as isize))
                                                                .offset(n as isize))
                                                                .offset(i as isize);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            (*(*(*NLH
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(m as isize))
                                            .offset(n as isize))
                                            .r += sumMul[0 as ::core::ffi::c_int as usize];
                                            (*(*(*NLH
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(m as isize))
                                            .offset(n as isize))
                                            .r += sumMul[1 as ::core::ffi::c_int as usize];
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
    } else if *CGlobals::VPS_j_dependency.offset(wakg as isize) == 1 as ::core::ffi::c_int {
        'port_c_scope_11987: {
            'port_c_scope_11988: {
                m = 0 as ::core::ffi::c_int;
                while m < *CGlobals::Spe_Total_NO.offset(Cwan as isize) {
                    'port_c_scope_11992: {
                        'port_c_scope_11993: {
                            n = 0 as ::core::ffi::c_int;
                            while n < *CGlobals::Spe_Total_NO.offset(Hwan as isize) {
                                'port_c_scope_11997: {
                                    sum0 = Complex(0.0f64, 0.0f64);
                                    sum1 = Complex(0.0f64, 0.0f64);
                                    sum2 = Complex(0.0f64, 0.0f64);
                                    GA_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                    GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                        .offset(k as isize);
                                    if GB_AN == CGlobals::Core_Hole_Atom {
                                        'port_c_scope_12118: {
                                            L = 0 as ::core::ffi::c_int;
                                            'port_c_scope_12120: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l
                                                    <= *CGlobals::Spe_MaxL_Basis
                                                        .offset(wakg as isize)
                                                {
                                                    'port_c_scope_12124: {
                                                        'port_c_scope_12125: {
                                                            mul = 0 as ::core::ffi::c_int;
                                                            while mul
                                                                < *(*CGlobals::Spe_Num_Basis
                                                                    .offset(wakg as isize))
                                                                .offset(l as isize)
                                                            {
                                                                'port_c_scope_12129: {
                                                                    apply_flag =
                                                                        0 as ::core::ffi::c_int;
                                                                    if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 0 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23474: {
                                                                            L2 = 0 as ::core::ffi::c_int;
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"p\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 1 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23477: {
                                                                            L2 = 2 as ::core::ffi::c_int;
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 2 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23480: {
                                                                            L2 = 4 as ::core::ffi::c_int;
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else if strcmp(
                                                                        &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                                                                        b"f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    ) == 0 as ::core::ffi::c_int && l == 3 as ::core::ffi::c_int
                                                                        && mul == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_23483: {
                                                                            L2 = 6 as ::core::ffi::c_int;
                                                                            apply_flag = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    if apply_flag
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_12145: {
                                                                            if L2 == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_22754: {
                                                                                    if CGlobals::Core_Hole_J == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_23427: {
                                                                                            d12_p12 = penalty_value;
                                                                                            d12_m12 = penalty_value;
                                                                                        }
                                                                                    } else {
                                                                                        'port_c_scope_23428: {
                                                                                            d12_p12 = penalty_value
                                                                                                * (CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d12_m12 = penalty_value
                                                                                                * (CGlobals::Core_Hole_J == 2 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            } else if L2 == 2 as ::core::ffi::c_int {
                                                                                'port_c_scope_22757: {
                                                                                    if CGlobals::Core_Hole_J == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_23291: {
                                                                                            d32_p32 = penalty_value / 3.0f64;
                                                                                            d32_p12 = penalty_value / 3.0f64;
                                                                                            d32_m12 = penalty_value / 3.0f64;
                                                                                            d32_m32 = penalty_value / 3.0f64;
                                                                                            d12_p12 = penalty_value / 3.0f64;
                                                                                            d12_m12 = penalty_value / 3.0f64;
                                                                                        }
                                                                                    } else {
                                                                                        'port_c_scope_23292: {
                                                                                            d32_p32 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_p12 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 2 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_m12 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 3 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_m32 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 4 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d12_p12 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 5 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d12_m12 = penalty_value / 3.0f64
                                                                                                * (CGlobals::Core_Hole_J == 6 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            } else if L2 == 4 as ::core::ffi::c_int {
                                                                                'port_c_scope_22760: {
                                                                                    if CGlobals::Core_Hole_J == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_23071: {
                                                                                            d52_p52 = penalty_value / 5.0f64;
                                                                                            d52_p32 = penalty_value / 5.0f64;
                                                                                            d52_p12 = penalty_value / 5.0f64;
                                                                                            d52_m12 = penalty_value / 5.0f64;
                                                                                            d52_m32 = penalty_value / 5.0f64;
                                                                                            d52_m52 = penalty_value / 5.0f64;
                                                                                            d32_p32 = penalty_value / 5.0f64;
                                                                                            d32_p12 = penalty_value / 5.0f64;
                                                                                            d32_m12 = penalty_value / 5.0f64;
                                                                                            d32_m32 = penalty_value / 5.0f64;
                                                                                        }
                                                                                    } else {
                                                                                        'port_c_scope_23072: {
                                                                                            d52_p52 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_p32 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 2 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_p12 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 3 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m12 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 4 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m32 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 5 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m52 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 6 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_p32 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 7 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_p12 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 8 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_m12 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 9 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d32_m32 = penalty_value / 5.0f64
                                                                                                * (CGlobals::Core_Hole_J == 10 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            } else if L2 == 6 as ::core::ffi::c_int {
                                                                                'port_c_scope_22763: {
                                                                                    if CGlobals::Core_Hole_J == 0 as ::core::ffi::c_int {
                                                                                        'port_c_scope_22766: {
                                                                                            d72_p72 = penalty_value / 7.0f64;
                                                                                            d72_p52 = penalty_value / 7.0f64;
                                                                                            d72_p32 = penalty_value / 7.0f64;
                                                                                            d72_p12 = penalty_value / 7.0f64;
                                                                                            d72_m12 = penalty_value / 7.0f64;
                                                                                            d72_m32 = penalty_value / 7.0f64;
                                                                                            d72_m52 = penalty_value / 7.0f64;
                                                                                            d72_m72 = penalty_value / 7.0f64;
                                                                                            d52_p52 = penalty_value / 7.0f64;
                                                                                            d52_p32 = penalty_value / 7.0f64;
                                                                                            d52_p12 = penalty_value / 7.0f64;
                                                                                            d52_m12 = penalty_value / 7.0f64;
                                                                                            d52_m32 = penalty_value / 7.0f64;
                                                                                            d52_m52 = penalty_value / 7.0f64;
                                                                                        }
                                                                                    } else {
                                                                                        'port_c_scope_22767: {
                                                                                            d72_p72 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 1 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_p52 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 2 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_p32 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 3 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_p12 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 4 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_m12 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 5 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_m32 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 6 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_m52 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 7 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d72_m72 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 8 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_p52 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 9 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_p32 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 10 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_p12 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 11 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m12 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 12 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m32 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 13 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                            d52_m52 = penalty_value / 7.0f64
                                                                                                * (CGlobals::Core_Hole_J == 14 as ::core::ffi::c_int)
                                                                                                    as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                                                                'port_c_scope_18816: {
                                                                                    if L2 == 2 as ::core::ffi::c_int {
                                                                                        'port_c_scope_18819: {
                                                                                            sum2.r
                                                                                                += d32_m12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - d32_p12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize);
                                                                                            sum2.i
                                                                                                += -d32_m12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    + d32_p12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                            sum2.r
                                                                                                -= d12_m12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - d12_p12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize);
                                                                                            sum2.i
                                                                                                -= -d12_m12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    + d12_p12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                        }
                                                                                    } else if L2 == 4 as ::core::ffi::c_int {
                                                                                        'port_c_scope_18822: {
                                                                                            sum2.r
                                                                                                += -sqrt(3.0f64) * d52_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(3.0f64) * d52_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    + d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                            sum2.i
                                                                                                += sqrt(3.0f64) * d52_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(3.0f64) * d52_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                            sum2.r
                                                                                                -= -sqrt(3.0f64) * d32_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(3.0f64) * d32_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + d32_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - d32_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    + d32_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - d32_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                            sum2.i
                                                                                                -= sqrt(3.0f64) * d32_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(3.0f64) * d32_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + d32_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - d32_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - d32_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + d32_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                        }
                                                                                    } else if L2 == 6 as ::core::ffi::c_int {
                                                                                        'port_c_scope_18825: {
                                                                                            sum2.r
                                                                                                += -sqrt(6.0f64) * d72_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(6.0f64) * d72_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    - sqrt(2.5f64) * d72_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d72_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d72_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d72_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d72_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d72_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d72_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d72_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                            sum2.i
                                                                                                += sqrt(6.0f64) * d72_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(6.0f64) * d72_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + sqrt(2.5f64) * d72_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d72_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d72_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d72_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d72_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d72_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d72_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d72_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                            sum2.r
                                                                                                -= -sqrt(6.0f64) * d52_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(6.0f64) * d52_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    - sqrt(2.5f64) * d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d52_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d52_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d52_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d52_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                            sum2.i
                                                                                                -= sqrt(6.0f64) * d52_p12
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mc_AN as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(m as isize))
                                                                                                        .offset(L as isize)
                                                                                                    * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(Mj_AN as isize))
                                                                                                        .offset(kl as isize))
                                                                                                        .offset(n as isize))
                                                                                                        .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(6.0f64) * d52_m12
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset(L as isize)
                                                                                                    + sqrt(2.5f64) * d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(2.5f64) * d52_p32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(2.5f64) * d52_m32
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d52_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d52_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                                    - sqrt(1.5f64) * d52_p52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                    + sqrt(1.5f64) * d52_m52
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mc_AN as isize))
                                                                                                            .offset(k as isize))
                                                                                                            .offset(m as isize))
                                                                                                            .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                            .offset(Mj_AN as isize))
                                                                                                            .offset(kl as isize))
                                                                                                            .offset(n as isize))
                                                                                                            .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            if L2 == 2 as ::core::ffi::c_int {
                                                                                'port_c_scope_15929: {
                                                                                    tmp0 = (d32_m12 - 3.0f64 * d32_p32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(L as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (-d32_m12 + 3.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.i += 0.5f64 * tmp0;
                                                                                    tmp0 = (-d32_p12 + 3.0f64 * d32_m32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(L as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (d32_p12 - 3.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.i += 0.5f64 * tmp0;
                                                                                    tmp0 = d12_m12
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(L as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        - d12_m12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.i += tmp0;
                                                                                    tmp0 = -d12_p12
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(L as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + d12_p12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.i += tmp0;
                                                                                }
                                                                            } else if L2 == 4 as ::core::ffi::c_int {
                                                                                'port_c_scope_15932: {
                                                                                    tmp0 = (d52_m32 - 5.0f64 * d52_p52)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        + (-d52_m32 + 5.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (2.0f64 * d52_m12 - 4.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        + (-2.0f64 * d52_m12 + 4.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.i += 0.5f64 * tmp0;
                                                                                    tmp0 = -(d52_p32 - 5.0f64 * d52_m52)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        - (-d52_p32 + 5.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        - (2.0f64 * d52_p12 - 4.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        - (-2.0f64 * d52_p12 + 4.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.i += 0.5f64 * tmp0;
                                                                                    tmp0 = 4.0f64 * d32_m32
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        + -4.0f64 * d32_m32
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (3.0f64 * d32_m12 - d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        + (-3.0f64 * d32_m12 + d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.i += 0.5f64 * tmp0;
                                                                                    tmp0 = -4.0f64 * d32_p32
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        + 4.0f64 * d32_p32
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        - (3.0f64 * d32_p12 - d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        - (-3.0f64 * d32_p12 + d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.i += 0.5f64 * tmp0;
                                                                                }
                                                                            } else if L2 == 6 as ::core::ffi::c_int {
                                                                                'port_c_scope_15935: {
                                                                                    tmp0 = (3.0f64 * d72_m12 - 5.0f64 * d72_p32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        + (-3.0f64 * d72_m12 + 5.0f64 * d72_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (2.0f64 * d72_m32 - 6.0f64 * d72_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        + (-2.0f64 * d72_m32 + 6.0f64 * d72_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                        + (1.0f64 * d72_m52 - 7.0f64 * d72_p72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                        + (-1.0f64 * d72_m52 + 7.0f64 * d72_p72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum0.i += 0.5f64 * tmp0;
                                                                                    tmp0 = -(3.0f64 * d72_p12 - 5.0f64 * d72_m32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        - (-3.0f64 * d72_p12 + 5.0f64 * d72_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        - (2.0f64 * d72_p32 - 6.0f64 * d72_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        - (-2.0f64 * d72_p32 + 6.0f64 * d72_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                        - (1.0f64 * d72_p52 - 7.0f64 * d72_m72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                        - (-1.0f64 * d72_p52 + 7.0f64 * d72_m72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum1.i += 0.5f64 * tmp0;
                                                                                    tmp0 = (4.0f64 * d52_m12 - 2.0f64 * d52_p32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        + (-4.0f64 * d52_m12 + 2.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        + (5.0f64 * d52_m32 - 1.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        + (-5.0f64 * d52_m32 + 1.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                        + 6.0f64 * d52_m52
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                        + -6.0f64 * d52_m52
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum0.i += 0.5f64 * tmp0;
                                                                                    tmp0 = -(4.0f64 * d52_p12 - 2.0f64 * d52_m32)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mc_AN as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(Mj_AN as isize))
                                                                                            .offset(kl as isize))
                                                                                            .offset(n as isize))
                                                                                            .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                        - (-4.0f64 * d52_p12 + 2.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                        - (5.0f64 * d52_p32 - 1.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                        - (-5.0f64 * d52_p32 + 1.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                        - 6.0f64 * d52_p52
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                        - -6.0f64 * d52_p52
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum1.i += 0.5f64 * tmp0;
                                                                                }
                                                                            }
                                                                            if L2 == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_12151: {
                                                                                    sum0.r
                                                                                        += d12_p12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += d12_m12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                }
                                                                            } else if L2 == 2 as ::core::ffi::c_int {
                                                                                'port_c_scope_12154: {
                                                                                    sum0.r
                                                                                        += 0.5f64 * (d32_m12 + 3.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (d32_m12 + 3.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d32_p12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (d32_p12 + 3.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (d32_p12 + 3.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d32_m12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += d12_m12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += d12_m12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += d12_p12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += d12_p12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += d12_p12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += d12_m12
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                }
                                                                            } else if L2 == 4 as ::core::ffi::c_int {
                                                                                'port_c_scope_12157: {
                                                                                    sum0.r
                                                                                        += 0.5f64 * (6.0f64 * d52_p12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (1.0f64 * d52_m32 + 5.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (1.0f64 * d52_m32 + 5.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (2.0f64 * d52_m12 + 4.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (2.0f64 * d52_m12 + 4.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (6.0f64 * d52_m12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (1.0f64 * d52_p32 + 5.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (1.0f64 * d52_p32 + 5.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (2.0f64 * d52_p12 + 4.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (2.0f64 * d52_p12 + 4.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d32_p12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (3.0f64 * d32_m12 + 1.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (3.0f64 * d32_m12 + 1.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d32_m12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d32_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (3.0f64 * d32_p12 + 1.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (3.0f64 * d32_p12 + 1.0f64 * d32_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                }
                                                                            } else if L2 == 6 as ::core::ffi::c_int {
                                                                                'port_c_scope_12160: {
                                                                                    sum0.r
                                                                                        += 0.5f64 * (8.0f64 * d72_p12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (3.0f64 * d72_m12 + 5.0f64 * d72_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (3.0f64 * d72_m12 + 5.0f64 * d72_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (2.0f64 * d72_m32 + 6.0f64 * d72_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (2.0f64 * d72_m32 + 6.0f64 * d72_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (1.0f64 * d72_m52 + 7.0f64 * d72_p72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (1.0f64 * d72_m52 + 7.0f64 * d72_p72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (8.0f64 * d72_m12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (3.0f64 * d72_p12 + 5.0f64 * d72_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (3.0f64 * d72_p12 + 5.0f64 * d72_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (2.0f64 * d72_p32 + 6.0f64 * d72_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (2.0f64 * d72_p32 + 6.0f64 * d72_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (1.0f64 * d72_p52 + 7.0f64 * d72_m72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (1.0f64 * d72_p52 + 7.0f64 * d72_m72)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (6.0f64 * d52_p12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d52_m12 + 2.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (4.0f64 * d52_m12 + 2.0f64 * d52_p32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (5.0f64 * d52_m32 + 1.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (5.0f64 * d52_m32 + 1.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (6.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum0.r
                                                                                        += 0.5f64 * (6.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (6.0f64 * d52_m12)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(L as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset(L as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d52_p12 + 2.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 1 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (4.0f64 * d52_p12 + 2.0f64 * d52_m32)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 2 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (5.0f64 * d52_p32 + 1.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 3 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (5.0f64 * d52_p32 + 1.0f64 * d52_m52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 4 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (6.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 5 as ::core::ffi::c_int) as isize);
                                                                                    sum1.r
                                                                                        += 0.5f64 * (6.0f64 * d52_p52)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize)
                                                                                            * *(*(*(*(*CGlobals::OLP_CH.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(Mj_AN as isize))
                                                                                                .offset(kl as isize))
                                                                                                .offset(n as isize))
                                                                                                .offset((L + 6 as ::core::ffi::c_int) as isize);
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    L += 2 as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int;
                                                                }
                                                                mul += 1;
                                                            }
                                                        }
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                    }
                                    (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum0.r;
                                    (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum1.r;
                                    (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .r += sum2.r;
                                    (*(*(*NLH.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum0.i;
                                    (*(*(*NLH.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum1.i;
                                    (*(*(*NLH.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(m as isize))
                                    .offset(n as isize))
                                    .i += sum2.i;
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
    'port_c_scope_11951: {
        i = 0 as ::core::ffi::c_int;
        while i < 2 as ::core::ffi::c_int {
            'port_c_scope_11963: {
                free(*penalty.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(penalty as *mut ::core::ffi::c_void);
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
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
        pub(super) static mut Ucc: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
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
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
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
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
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
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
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
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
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
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
